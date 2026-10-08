use serde::{Deserialize, Serialize};

use super::{primitives::RequiredText, SelfSubjectId, ValidationError};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RawUserTurnId(String);

impl RawUserTurnId {
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ValidationError::EmptyText {
                field: "raw_user_turn_id",
            });
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RawUserTurnId {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<RawUserTurnId> for String {
    fn from(value: RawUserTurnId) -> Self {
        value.0
    }
}

/// An immutable, user-authored communication source. Its contents are not validated facts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawUserTurn {
    id: RawUserTurnId,
    subject_id: SelfSubjectId,
    text: RequiredText,
    submitted_at_ms: i64,
}

impl RawUserTurn {
    pub fn new(
        id: RawUserTurnId,
        subject_id: SelfSubjectId,
        text: impl Into<String>,
        submitted_at_ms: i64,
    ) -> Result<Self, ValidationError> {
        if submitted_at_ms < 0 {
            return Err(ValidationError::NegativeTimestamp {
                field: "submitted_at_ms",
            });
        }
        Ok(Self {
            id,
            subject_id,
            text: RequiredText::new("raw_user_turn_text", text)?,
            submitted_at_ms,
        })
    }

    pub fn id(&self) -> &RawUserTurnId {
        &self.id
    }
    pub fn subject_id(&self) -> &SelfSubjectId {
        &self.subject_id
    }
    pub fn text(&self) -> &str {
        self.text.as_str()
    }
    pub fn submitted_at_ms(&self) -> i64 {
        self.submitted_at_ms
    }
}

/// Transient receipt used to bind a reviewed choice to the same live submission.
/// Exact text is checked at write time and is never copied into provenance storage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawUserTurnReceipt {
    pub id: RawUserTurnId,
    pub submitted_at_ms: i64,
    pub text: String,
}

impl RawUserTurnReceipt {
    pub fn new(id: String, submitted_at_ms: i64, text: String) -> Result<Self, ValidationError> {
        let id = RawUserTurnId::new(id)?;
        if submitted_at_ms < 0 {
            return Err(ValidationError::NegativeTimestamp {
                field: "submitted_at_ms",
            });
        }
        if text.trim().is_empty() {
            return Err(ValidationError::EmptyText {
                field: "raw_user_turn_text",
            });
        }
        Ok(Self {
            id,
            submitted_at_ms,
            text,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_user_source_round_trips_without_interpretation_fields() {
        let turn = RawUserTurn::new(
            RawUserTurnId::new("turn").unwrap(),
            SelfSubjectId::new("self").unwrap(),
            "  中文 English 😊\nsecond line  ",
            42,
        )
        .unwrap();
        assert_eq!(turn.text(), "  中文 English 😊\nsecond line  ");
        let value = serde_json::to_value(&turn).unwrap();
        assert_eq!(value["text"], turn.text());
        for field in [
            "emotion",
            "belief",
            "inference",
            "careState",
            "assistantResponse",
        ] {
            assert!(value.get(field).is_none());
        }
        assert_eq!(
            serde_json::from_value::<RawUserTurn>(value.clone()).unwrap(),
            turn
        );
        let mut invalid = value;
        invalid
            .as_object_mut()
            .unwrap()
            .insert("inference".into(), serde_json::json!("true"));
        assert!(serde_json::from_value::<RawUserTurn>(invalid).is_err());
        assert!(RawUserTurn::new(
            RawUserTurnId::new("other").unwrap(),
            SelfSubjectId::new("self").unwrap(),
            " \u{3000}",
            0
        )
        .is_err());
        assert!(RawUserTurn::new(
            RawUserTurnId::new("other").unwrap(),
            SelfSubjectId::new("self").unwrap(),
            "valid",
            -1
        )
        .is_err());
    }
}
