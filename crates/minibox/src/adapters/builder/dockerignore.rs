//! Lightweight Docker ignore matching for native build contexts.

use anyhow::{Context, Result};
use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use std::path::Path;

#[derive(Debug, Clone)]
struct Rule {
    negated: bool,
    directory_only: bool,
}

/// Ordered `.dockerignore` rules using Docker-style last-match precedence.
#[derive(Debug, Clone)]
pub(super) struct DockerIgnore {
    rules: Vec<Rule>,
    globs: GlobSet,
    /// Maps each compiled glob back to the rule that contributed it, so a
    /// `GlobSet` match can be resolved through last-match-wins precedence.
    glob_rule_indices: Vec<usize>,
}

impl DockerIgnore {
    pub(super) fn load(context: &Path) -> Result<Self> {
        let path = context.join(".dockerignore");
        if !path.exists() {
            return Ok(Self {
                rules: Vec::new(),
                globs: GlobSetBuilder::new()
                    .build()
                    .context("build empty glob set")?,
                glob_rule_indices: Vec::new(),
            });
        }
        let contents =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        Self::parse(&contents)
    }

    fn parse(contents: &str) -> Result<Self> {
        let mut rules = Vec::new();
        let mut glob_builder = GlobSetBuilder::new();
        let mut glob_rule_indices = Vec::new();

        for (index, line) in contents.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (negated, line) = line
                .strip_prefix('!')
                .map_or((false, line), |pattern| (true, pattern));
            if line.is_empty() {
                continue;
            }
            let directory_only = line.ends_with('/');
            let anchored = line.starts_with('/');
            let pattern = line.trim_start_matches('/').trim_end_matches('/');
            let rule_index = rules.len();

            for candidate_pattern in glob_pattern_variants(pattern, anchored) {
                let glob = compile_glob(&candidate_pattern).with_context(|| {
                    format!("compile .dockerignore line {} ({pattern:?})", index + 1)
                })?;
                glob_builder.add(glob);
                glob_rule_indices.push(rule_index);
            }
            rules.push(Rule {
                negated,
                directory_only,
            });
        }

        let globs = glob_builder
            .build()
            .context("build .dockerignore glob set")?;
        Ok(Self {
            rules,
            globs,
            glob_rule_indices,
        })
    }

    pub(super) fn is_ignored(&self, relative: &Path, is_directory: bool) -> bool {
        let path = relative
            .components()
            .map(|component| component.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if path.is_empty() {
            return false;
        }

        let parts: Vec<&str> = path.split('/').collect();
        let mut ignored = false;
        for length in 1..=parts.len() {
            let candidate = parts[..length].join("/");
            let candidate_is_directory = length < parts.len() || is_directory;
            let mut matched_rule = None;

            for glob_index in self.globs.matches(Path::new(&candidate)) {
                let Some(rule_index) = self.glob_rule_indices.get(glob_index).copied() else {
                    continue;
                };
                let rule = &self.rules[rule_index];
                if rule.directory_only && !candidate_is_directory {
                    continue;
                }
                matched_rule =
                    Some(matched_rule.map_or(rule_index, |current: usize| current.max(rule_index)));
            }

            if let Some(rule_index) = matched_rule {
                ignored = !self.rules[rule_index].negated;
            }
        }
        ignored
    }
}

/// Expand a Docker pattern into the glob forms needed by the existing
/// prefix-matching layering: anchored patterns match only the candidate;
/// unanchored patterns also match at any depth.
fn glob_pattern_variants(pattern: &str, anchored: bool) -> Vec<String> {
    if anchored {
        return vec![pattern.to_string()];
    }
    let mut variants = vec![pattern.to_string()];
    if !pattern.starts_with("**/") {
        variants.push(format!("**/{pattern}"));
    }
    variants
}

fn compile_glob(pattern: &str) -> Result<Glob> {
    GlobBuilder::new(pattern)
        .literal_separator(true)
        .backslash_escape(true)
        .build()
        .with_context(|| format!("invalid glob pattern {pattern:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn comments_blanks_negation_and_directory_patterns_follow_order() {
        let rules = DockerIgnore::parse("# comment\n\ntarget/\n*.txt\n!keep.txt\n")
            .expect("parse .dockerignore");
        assert!(rules.is_ignored(Path::new("target/debug/app"), false));
        assert!(rules.is_ignored(Path::new("nested/drop.txt"), false));
        assert!(!rules.is_ignored(Path::new("nested/keep.txt"), false));
    }

    #[test]
    fn anchored_and_unanchored_patterns_differ() {
        let rules = DockerIgnore::parse("/root-only\ncache/data\n**/secret\n")
            .expect("parse .dockerignore");
        assert!(rules.is_ignored(Path::new("root-only"), false));
        assert!(!rules.is_ignored(Path::new("nested/root-only"), false));
        assert!(rules.is_ignored(Path::new("nested/cache/data/file"), false));
        assert!(rules.is_ignored(Path::new("secret"), false));
        assert!(rules.is_ignored(Path::new("nested/secret"), false));
    }

    #[test]
    fn character_classes_and_alternations_are_supported() {
        let rules = DockerIgnore::parse("[a-z]*.log\n*.{pem,key}\n").expect("parse .dockerignore");
        assert!(rules.is_ignored(Path::new("build.log"), false));
        assert!(rules.is_ignored(Path::new("server.pem"), false));
        assert!(rules.is_ignored(Path::new("server.key"), false));
    }

    #[test]
    fn backslash_escapes_glob_metacharacters() {
        let rules = DockerIgnore::parse("literal\\*.txt\n").expect("parse .dockerignore");
        assert!(rules.is_ignored(Path::new("literal*.txt"), false));
        assert!(!rules.is_ignored(Path::new("literalabc.txt"), false));
    }

    #[test]
    fn globset_matcher_agrees_with_legacy_on_shared_grammar() {
        // Kept as a test-only oracle so the replacement cannot silently change
        // the `*`, `**`, `?`, and `/`-boundary behaviour the old matcher had.
        let patterns = [
            "*.txt",
            "target",
            "**/secret",
            "cache/data",
            "secret*",
            "a?.txt",
            "docs/**",
            "nested/*.tmp",
            "root-only",
        ];
        let values = [
            "target",
            "target/debug",
            "cache/data",
            "nested/cache/data/file",
            "secret",
            "nested/secret",
            "a1.txt",
            "docs",
            "docs/a/b",
            "nested/a.tmp",
            "root-only",
            "nested/root-only",
            "other.txt",
        ];

        for pattern in patterns {
            let matcher = compile_glob(pattern)
                .expect("compile shared grammar pattern")
                .compile_matcher();
            for value in values {
                assert_eq!(
                    legacy_glob_matches(pattern, value),
                    matcher.is_match(value),
                    "pattern {pattern:?}, value {value:?}"
                );
            }
        }
    }

    proptest! {
        #[test]
        fn character_class_patterns_never_under_match(letter in "[a-z]", tail in "[a-z]{0,6}") {
            let rules = DockerIgnore::parse("[a-z]*.log\n").expect("parse .dockerignore");
            let path = format!("{letter}{tail}.log");
            prop_assert!(rules.is_ignored(Path::new(&path), false));
        }

        #[test]
        fn recursive_patterns_never_under_match(
            prefix in proptest::collection::vec("[a-z]{1,5}", 0..4)
        ) {
            let rules = DockerIgnore::parse("**/secret\n").expect("parse .dockerignore");
            let mut path = prefix.join("/");
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str("secret");
            prop_assert!(rules.is_ignored(Path::new(&path), false));
        }
    }

    fn legacy_glob_matches(pattern: &str, value: &str) -> bool {
        let pattern = pattern.as_bytes();
        let value = value.as_bytes();
        let mut memo = vec![vec![None; value.len() + 1]; pattern.len() + 1];
        legacy_glob_matches_at(pattern, value, 0, 0, &mut memo)
    }

    fn legacy_glob_matches_at(
        pattern: &[u8],
        value: &[u8],
        pattern_index: usize,
        value_index: usize,
        memo: &mut [Vec<Option<bool>>],
    ) -> bool {
        if let Some(result) = memo[pattern_index][value_index] {
            return result;
        }
        let result = if pattern_index == pattern.len() {
            value_index == value.len()
        } else if pattern[pattern_index] == b'*' {
            let recursive = pattern.get(pattern_index + 1) == Some(&b'*');
            let next_pattern = pattern_index + usize::from(recursive) + 1;
            let zero_directories = recursive
                && pattern.get(next_pattern) == Some(&b'/')
                && legacy_glob_matches_at(pattern, value, next_pattern + 1, value_index, memo);
            zero_directories
                || legacy_glob_matches_at(pattern, value, next_pattern, value_index, memo)
                || (value_index < value.len()
                    && (recursive || value[value_index] != b'/')
                    && legacy_glob_matches_at(pattern, value, pattern_index, value_index + 1, memo))
        } else if value_index < value.len()
            && (pattern[pattern_index] == b'?' || pattern[pattern_index] == value[value_index])
        {
            legacy_glob_matches_at(pattern, value, pattern_index + 1, value_index + 1, memo)
        } else {
            false
        };
        memo[pattern_index][value_index] = Some(result);
        result
    }
}
