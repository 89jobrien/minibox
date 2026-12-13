//! Client for the `TypeSafe` `systemone` API (`POST /v1/systemone`).
//!
//! Served by kev (`python -m kev.serve`, default port 8009) and by Ollama for
//! tev1 (`http://localhost:11434`). The request and response shapes are the
//! same for both.

use std::collections::BTreeMap;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;

use crate::{DecisionError, DecisionModel, Question, SystemOneResponse, validate_questions};

/// Model name the kev server expects in the request body (README example).
pub const KEV_MODEL: &str = "kev-latest";
/// Model name for tev1 served by Ollama.
pub const TEV1_MODEL: &str = "tev1";

const PATH: &str = "/v1/systemone";

/// HTTP client for a `systemone` server.
pub struct SystemOneClient {
    http: reqwest::Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
}

impl SystemOneClient {
    /// Client for `base_url` that sends `model` in each request body.
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url: base_url.into(),
            model: model.into(),
            api_key: None,
        }
    }

    /// Client for a kev server.
    pub fn kev(base_url: impl Into<String>) -> Self {
        Self::new(base_url, KEV_MODEL)
    }

    /// Client for tev1 served by Ollama.
    pub fn tev1(base_url: impl Into<String>) -> Self {
        Self::new(base_url, TEV1_MODEL)
    }

    /// Send `Authorization: Bearer <key>`. Needed when the kev server sets `KEV_API_KEY`.
    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    fn url(&self) -> String {
        format!("{}{PATH}", self.base_url.trim_end_matches('/'))
    }
}

#[derive(Serialize)]
struct WireRequest<'a> {
    state: &'a Value,
    model: &'a str,
    questions: &'a BTreeMap<String, Question>,
}

#[async_trait]
impl DecisionModel for SystemOneClient {
    async fn evaluate(
        &self,
        state: &Value,
        questions: &BTreeMap<String, Question>,
    ) -> Result<SystemOneResponse, DecisionError> {
        validate_questions(questions)?;

        let body = WireRequest {
            state,
            model: &self.model,
            questions,
        };

        tracing::debug!(
            model = %self.model,
            questions = questions.len(),
            "decision: evaluating typed questions"
        );

        let mut request = self.http.post(self.url()).json(&body);
        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }

        let response = request
            .send()
            .await
            .map_err(|e| DecisionError::Transport(e.to_string()))?;

        let status = response.status();
        if status == reqwest::StatusCode::UNPROCESSABLE_ENTITY {
            let detail = response.text().await.unwrap_or_default();
            return Err(DecisionError::Rejected(detail));
        }
        if !status.is_success() {
            return Err(DecisionError::Transport(format!("HTTP {status}")));
        }

        response
            .json::<SystemOneResponse>()
            .await
            .map_err(|e| DecisionError::Malformed(e.to_string()))
    }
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
    use crate::Answer;
    use serde_json::json;
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// Verbatim example response from the kev README (Kev-4B).
    const README_RESPONSE: &str = r#"{
      "model": "kev-latest",
      "answers": {
        "department":  { "type": "choice", "choice": "returns", "confidence": 0.21,
                         "probabilities": { "returns": 0.47, "shipping": 0.28, "billing": 0.25 } },
        "escalate":    { "type": "noul", "noul": 0.93 },
        "frustration": { "type": "score", "score": 1.44, "confidence": 0.34,
                         "legend": { "0": "Calm", "1": "Frustrated", "2": "Very angry" },
                         "probabilities": { "0": 0.00, "1": 0.56, "2": 0.44 } }
      },
      "usage": { "input_tokens": 101, "output_tokens": 161 },
      "latency_ms": 495
    }"#;

    fn ticket_questions() -> BTreeMap<String, Question> {
        BTreeMap::from([
            (
                "department".to_string(),
                Question::Choice {
                    instructions: Some("Which team should handle this?".to_string()),
                    criteria: BTreeMap::from([
                        (
                            "returns".to_string(),
                            Some("Exchanges, refunds, wrong or damaged items".to_string()),
                        ),
                        (
                            "shipping".to_string(),
                            Some("Delivery status, delays, lost packages".to_string()),
                        ),
                        (
                            "billing".to_string(),
                            Some("Charges, invoices, payment problems".to_string()),
                        ),
                    ]),
                },
            ),
            (
                "escalate".to_string(),
                Question::Noul {
                    instructions: Some("Does this need urgent human attention?".to_string()),
                    criteria: None,
                },
            ),
            (
                "frustration".to_string(),
                Question::Score {
                    instructions: Some("How frustrated is the customer?".to_string()),
                    criteria: vec![
                        "Calm".to_string(),
                        "Frustrated".to_string(),
                        "Very angry".to_string(),
                    ],
                },
            ),
        ])
    }

    #[test]
    fn parses_readme_example_response() {
        let parsed: SystemOneResponse = serde_json::from_str(README_RESPONSE).expect("parse");
        assert_eq!(parsed.model, "kev-latest");
        assert_eq!(parsed.usage.input_tokens, 101);
        assert_eq!(parsed.latency_ms, 495);
        match parsed.answers.get("escalate").expect("escalate") {
            Answer::Noul { noul } => assert!((noul - 0.93).abs() < f64::EPSILON),
            other => panic!("expected noul, got {other:?}"),
        }
        match parsed.answers.get("department").expect("department") {
            Answer::Choice { choice, .. } => assert_eq!(choice, "returns"),
            other => panic!("expected choice, got {other:?}"),
        }
    }

    #[test]
    fn request_matches_readme_question_shapes() {
        let value = serde_json::to_value(ticket_questions()).expect("serialize");
        assert_eq!(value["escalate"]["type"], "noul");
        assert_eq!(value["department"]["type"], "choice");
        assert_eq!(
            value["department"]["criteria"]["billing"],
            "Charges, invoices, payment problems"
        );
        assert_eq!(value["frustration"]["type"], "score");
        assert_eq!(value["frustration"]["criteria"][2], "Very angry");
        assert!(value["escalate"].get("criteria").is_none());
    }

    #[tokio::test]
    async fn evaluate_posts_typed_questions_and_parses_answers() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/systemone"))
            .and(body_partial_json(json!({
                "model": "tev1",
                "state": "Shoes arrived two weeks late.",
            })))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string(README_RESPONSE)
                    .insert_header("content-type", "application/json"),
            )
            .mount(&server)
            .await;

        let client = SystemOneClient::tev1(server.uri());
        let state = json!("Shoes arrived two weeks late.");
        let response = client
            .evaluate(&state, &ticket_questions())
            .await
            .expect("evaluate");
        assert!(matches!(
            response.answers.get("frustration"),
            Some(Answer::Score { .. })
        ));
    }

    #[tokio::test]
    async fn api_key_is_sent_as_bearer_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/systemone"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_string(README_RESPONSE))
            .expect(1)
            .mount(&server)
            .await;

        let client = SystemOneClient::kev(server.uri()).with_api_key("test-token");
        client
            .evaluate(&json!("x"), &ticket_questions())
            .await
            .expect("authorized");
    }

    #[tokio::test]
    async fn http_422_maps_to_rejected() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/systemone"))
            .respond_with(ResponseTemplate::new(422).set_body_string("bad question"))
            .mount(&server)
            .await;

        let client = SystemOneClient::kev(server.uri());
        let err = client
            .evaluate(&json!("x"), &ticket_questions())
            .await
            .expect_err("422");
        assert!(matches!(err, DecisionError::Rejected(ref body) if body == "bad question"));
    }

    #[tokio::test]
    async fn invalid_question_is_rejected_before_sending() {
        let client = SystemOneClient::kev("http://127.0.0.1:1");
        let questions = BTreeMap::from([(
            "frustration".to_string(),
            Question::Score {
                instructions: None,
                criteria: vec![],
            },
        )]);
        let err = client
            .evaluate(&json!("x"), &questions)
            .await
            .expect_err("invalid");
        assert!(matches!(err, DecisionError::InvalidQuestion { .. }));
    }
}
