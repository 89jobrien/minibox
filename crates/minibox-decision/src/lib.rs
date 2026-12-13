//! Typed-question decision models.
//!
//! A [`DecisionModel`] answers a set of typed [`Question`]s about a `state`
//! value. The wire format follows the `TypeSafe` `systemone` API, which both
//! kev and tev1 speak. Deterministic rules belong in code; use this for
//! bounded, fuzzy judgments only.

use std::collections::BTreeMap;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

pub mod systemone;

pub use systemone::SystemOneClient;

/// Maximum number of questions per request (tev1 limit).
pub const MAX_QUESTIONS: usize = 64;
/// Maximum options for a `choice` question or levels for a `score` question.
pub const MAX_OPTIONS: usize = 255;

/// A typed question. The map key in a request is the caller's chosen id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Question {
    /// Yes/no probability question.
    Noul {
        /// Text shown to the model describing what to decide.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
        /// Optional descriptions for the `true` and `false` outcomes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        criteria: Option<NoulCriteria>,
    },
    /// Pick one named option. Each option maps to a description, or `None`.
    Choice {
        /// Text shown to the model describing what to decide.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
        /// Option name to description (or `None` for no description).
        criteria: BTreeMap<String, Option<String>>,
    },
    /// Pick an ordinal level, ordered lowest to highest.
    Score {
        /// Text shown to the model describing what to decide.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instructions: Option<String>,
        /// Level descriptions, lowest first.
        criteria: Vec<String>,
    },
}

/// Optional descriptions for the `true` and `false` outcomes of a `noul` question.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoulCriteria {
    /// Description of the `true` outcome.
    #[serde(rename = "true", default, skip_serializing_if = "Option::is_none")]
    pub on_true: Option<String>,
    /// Description of the `false` outcome.
    #[serde(rename = "false", default, skip_serializing_if = "Option::is_none")]
    pub on_false: Option<String>,
}

/// One answer, keyed by the question id it answers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Answer {
    /// Probability that the `noul` question is true.
    Noul {
        /// Probability of yes.
        noul: f64,
    },
    /// Result of a `choice` question.
    Choice {
        /// The most likely option.
        choice: String,
        /// Model confidence in `choice`.
        confidence: f64,
        /// Probability of each option.
        probabilities: BTreeMap<String, f64>,
    },
    /// Result of a `score` question.
    Score {
        /// Mean level index, counting from 0.
        score: f64,
        /// Model confidence in `score`.
        confidence: f64,
        /// Level index to level description.
        legend: BTreeMap<String, String>,
        /// Probability of each level index.
        probabilities: BTreeMap<String, f64>,
    },
}

/// Token counts reported by the server.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Usage {
    /// Tokens in the request state and questions.
    pub input_tokens: u64,
    /// Tokens in the serialized answers.
    pub output_tokens: u64,
}

/// Successful `systemone` response.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SystemOneResponse {
    /// Model name the server reports it used.
    pub model: String,
    /// Answers keyed by the caller's question ids.
    pub answers: BTreeMap<String, Answer>,
    /// Token usage.
    pub usage: Usage,
    /// Server-side latency in milliseconds.
    pub latency_ms: u64,
}

/// Errors from building or sending a decision request.
#[derive(Debug, Error)]
pub enum DecisionError {
    /// The request could not be sent or the server returned an error status.
    #[error("decision request failed: {0}")]
    Transport(String),
    /// The response body did not match the expected schema.
    #[error("decision model returned an unparseable response: {0}")]
    Malformed(String),
    /// The server rejected the request (HTTP 422) with this body.
    #[error("decision request rejected (HTTP 422): {0}")]
    Rejected(String),
    /// The question set was empty.
    #[error("no questions to evaluate")]
    NoQuestions,
    /// More questions than the server accepts in one request.
    #[error("{0} questions exceeds the limit of 64")]
    TooManyQuestions(usize),
    /// A question has an out-of-range option or level count.
    #[error("question {id:?} is invalid: {reason}")]
    InvalidQuestion {
        /// Caller's id for the offending question.
        id: String,
        /// Which constraint was violated.
        reason: &'static str,
    },
}

/// Check question counts and option/level counts before sending a request.
pub fn validate_questions(questions: &BTreeMap<String, Question>) -> Result<(), DecisionError> {
    if questions.is_empty() {
        return Err(DecisionError::NoQuestions);
    }
    if questions.len() > MAX_QUESTIONS {
        return Err(DecisionError::TooManyQuestions(questions.len()));
    }
    for (id, question) in questions {
        let reason = match question {
            Question::Noul { .. } => None,
            Question::Choice { criteria, .. } => (criteria.is_empty()
                || criteria.len() > MAX_OPTIONS)
                .then_some("choice needs 1 to 255 options"),
            Question::Score { criteria, .. } => (criteria.is_empty()
                || criteria.len() > MAX_OPTIONS)
                .then_some("score needs 1 to 255 levels"),
        };
        if let Some(reason) = reason {
            return Err(DecisionError::InvalidQuestion {
                id: id.clone(),
                reason,
            });
        }
    }
    Ok(())
}

/// A backend that answers typed questions about a state value.
#[async_trait]
pub trait DecisionModel: Send + Sync {
    /// Ask every question in `questions` about `state` and return the answers.
    async fn evaluate(
        &self,
        state: &Value,
        questions: &BTreeMap<String, Question>,
    ) -> Result<SystemOneResponse, DecisionError>;
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::default_constructed_unit_structs
)]
mod tests {
    use super::*;

    fn choice(options: usize) -> Question {
        Question::Choice {
            instructions: None,
            criteria: (0..options).map(|i| (format!("o{i}"), None)).collect(),
        }
    }

    #[test]
    fn rejects_empty_question_set() {
        let err = validate_questions(&BTreeMap::new()).expect_err("empty");
        assert!(matches!(err, DecisionError::NoQuestions));
    }

    #[test]
    fn rejects_choice_without_options() {
        let questions = BTreeMap::from([("d".to_string(), choice(0))]);
        let err = validate_questions(&questions).expect_err("no options");
        assert!(matches!(err, DecisionError::InvalidQuestion { .. }));
    }

    #[test]
    fn rejects_too_many_questions() {
        let questions: BTreeMap<String, Question> = (0..=MAX_QUESTIONS)
            .map(|i| {
                (
                    format!("q{i}"),
                    Question::Noul {
                        instructions: None,
                        criteria: None,
                    },
                )
            })
            .collect();
        let err = validate_questions(&questions).expect_err("too many");
        assert!(matches!(err, DecisionError::TooManyQuestions(_)));
    }

    #[test]
    fn choice_serializes_with_type_tag_and_null_descriptions() {
        let value = serde_json::to_value(choice(1)).expect("serialize");
        assert_eq!(value["type"], "choice");
        assert_eq!(value["criteria"]["o0"], Value::Null);
    }
}
