# minibox-decision

Typed-question decision models. Internal workspace crate (`publish = false`).

A `DecisionModel` answers a set of typed `Question`s about a `state` value. The wire format
follows the `systemone` API spoken by both kev and tev1. Deterministic rules belong in code; use
this only for bounded, fuzzy judgments.

## Question types

| Type     | Answer                                              |
| -------- | --------------------------------------------------- |
| `Noul`   | Probability that a yes/no question is true          |
| `Choice` | One named option, each with an optional description |
| `Score`  | An ordinal level, listed lowest to highest          |

Requests are limited to `MAX_QUESTIONS` (64) questions, and `Choice`/`Score` questions to
`MAX_OPTIONS` (255) options. `validate_questions` enforces both before a request is sent.

## Public API

| API                                    | Purpose                                                                        |
| -------------------------------------- | ------------------------------------------------------------------------------ |
| `DecisionModel`                        | Async trait implemented by decision backends                                   |
| `Question`, `NoulCriteria`             | Typed questions, keyed by caller-chosen id                                     |
| `Answer`, `SystemOneResponse`, `Usage` | Responses and token usage                                                      |
| `DecisionError`                        | Validation and transport failures                                              |
| `systemone::SystemOneClient`           | HTTP client; `kev(base_url)` and `tev1(base_url)` constructors, `with_api_key` |

## Status

Standalone: no other workspace crate depends on it yet.
