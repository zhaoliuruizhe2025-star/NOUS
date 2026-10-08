use std::collections::{HashMap, HashSet};

use sqlx::{Sqlite, Transaction};

use crate::domain::RawUserTurnReceipt;

use super::{write_error, PersistenceError};

type SourceReferenceDatabaseRow = (
    String,
    String,
    String,
    i64,
    Option<String>,
    String,
    Option<String>,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StructuredKind {
    Situation,
    Observation,
    Thought,
}

impl StructuredKind {
    fn names(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Situation => (
                "situation_id",
                "situation_representation_origins",
                "situation_source_references",
            ),
            Self::Observation => (
                "observation_id",
                "observation_representation_origins",
                "observation_source_references",
            ),
            Self::Thought => (
                "thought_id",
                "thought_representation_origins",
                "thought_source_references",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ManualOriginKind {
    Entry,
    Correction,
}
impl ManualOriginKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Entry => "userManualEntry",
            Self::Correction => "userManualCorrection",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceReferenceRecord {
    pub(crate) id: String,
    pub(crate) raw_user_turn_id: Option<String>,
    pub(crate) deleted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RepresentationOriginRecord {
    pub(crate) target_id: String,
    pub(crate) representation_sequence: u32,
    pub(crate) origin_kind: ManualOriginKind,
    pub(crate) sources: Vec<SourceReferenceRecord>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StructuredProvenanceRecords {
    pub(crate) situations: Vec<RepresentationOriginRecord>,
    pub(crate) observations: Vec<RepresentationOriginRecord>,
    pub(crate) thoughts: Vec<RepresentationOriginRecord>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CaptureSourcePlan {
    pub(crate) situation: Vec<RawUserTurnReceipt>,
    pub(crate) observations: Vec<Vec<RawUserTurnReceipt>>,
    pub(crate) thoughts: Vec<Vec<RawUserTurnReceipt>>,
}

pub(crate) async fn insert_origin_and_sources(
    tx: &mut Transaction<'_, Sqlite>,
    kind: StructuredKind,
    target: &str,
    subject: &str,
    sequence: u32,
    sources: &[RawUserTurnReceipt],
) -> Result<(), PersistenceError> {
    const OP: &str = "insert_representation_provenance";
    let (column, origins, references) = kind.names();
    let mut seen = HashSet::new();
    for receipt in sources {
        if !seen.insert(receipt.id.as_str()) {
            return Err(PersistenceError::ConstraintViolation {
                operation: OP,
                detail: "duplicate source designation".into(),
            });
        }
        let live: Option<(String, i64, String)> = sqlx::query_as(
            "SELECT subject_id, submitted_at_ms, text FROM raw_user_turns WHERE id = ?",
        )
        .bind(receipt.id.as_str())
        .fetch_optional(&mut **tx)
        .await
        .map_err(PersistenceError::from)?;
        let Some((owner, submitted, text)) = live else {
            return Err(PersistenceError::SourceNotFound);
        };
        if owner != subject {
            return Err(PersistenceError::SubjectInvariant(
                "RawUserTurn belongs to another SelfSubject".into(),
            ));
        }
        if submitted != receipt.submitted_at_ms || text != receipt.text {
            return Err(PersistenceError::StaleSourceReceipt);
        }
    }
    let origin = if sequence == 0 {
        ManualOriginKind::Entry
    } else {
        ManualOriginKind::Correction
    };
    let correction = (sequence > 0).then_some(i64::from(sequence));
    sqlx::query(&format!("INSERT INTO {origins} ({column}, subject_id, representation_sequence, correction_sequence, origin_kind) VALUES (?, ?, ?, ?, ?)"))
        .bind(target).bind(subject).bind(i64::from(sequence)).bind(correction).bind(origin.as_str())
        .execute(&mut **tx).await.map_err(|e| write_error(OP, e))?;
    for receipt in sources {
        let id: String = sqlx::query_scalar("SELECT lower(hex(randomblob(16)))")
            .fetch_one(&mut **tx)
            .await
            .map_err(PersistenceError::from)?;
        sqlx::query(&format!("INSERT INTO {references} (id, {column}, subject_id, representation_sequence, raw_user_turn_id, source_status) VALUES (?, ?, ?, ?, ?, 'available')"))
            .bind(id).bind(target).bind(subject).bind(i64::from(sequence)).bind(receipt.id.as_str())
            .execute(&mut **tx).await.map_err(|e| write_error(OP, e))?;
    }
    Ok(())
}

pub(crate) async fn delete_target_provenance(
    tx: &mut Transaction<'_, Sqlite>,
    kind: StructuredKind,
    target: &str,
    subject: &str,
) -> Result<(), PersistenceError> {
    let (column, origins, references) = kind.names();
    for table in [references, origins] {
        sqlx::query(&format!(
            "DELETE FROM {table} WHERE {column} = ? AND subject_id = ?"
        ))
        .bind(target)
        .bind(subject)
        .execute(&mut **tx)
        .await
        .map_err(|e| write_error("delete_structured_provenance", e))?;
    }
    Ok(())
}

pub(crate) async fn mark_raw_source_deleted(
    tx: &mut Transaction<'_, Sqlite>,
    raw_id: &str,
    subject: &str,
) -> Result<(), PersistenceError> {
    for kind in [
        StructuredKind::Situation,
        StructuredKind::Observation,
        StructuredKind::Thought,
    ] {
        let (_, _, table) = kind.names();
        sqlx::query(&format!("UPDATE {table} SET raw_user_turn_id = NULL, source_status = 'deleted' WHERE raw_user_turn_id = ? AND subject_id = ? AND source_status = 'available'"))
            .bind(raw_id).bind(subject).execute(&mut **tx).await
            .map_err(|e| write_error("delete_raw_user_turn", e))?;
    }
    Ok(())
}

fn invalid(detail: &str) -> PersistenceError {
    PersistenceError::DataInconsistent(format!("structured source provenance: {detail}"))
}

async fn load_kind(
    tx: &mut Transaction<'_, Sqlite>,
    kind: StructuredKind,
    valid: &[(String, String, usize)],
) -> Result<Vec<RepresentationOriginRecord>, PersistenceError> {
    let (column, origins_table, references_table) = kind.names();
    let targets: HashMap<&str, (&str, usize)> = valid
        .iter()
        .map(|(id, subject, count)| (id.as_str(), (subject.as_str(), *count)))
        .collect();
    let rows: Vec<(String, String, i64, Option<i64>, String)> = sqlx::query_as(&format!(
        "SELECT {column}, subject_id, representation_sequence, correction_sequence, origin_kind FROM {origins_table} ORDER BY {column}, representation_sequence"
    )).fetch_all(&mut **tx).await.map_err(PersistenceError::from)?;
    let mut origins = Vec::with_capacity(rows.len());
    let mut positions = HashMap::new();
    for (target, subject, sequence, correction, origin) in rows {
        let Some(&(owner, count)) = targets.get(target.as_str()) else {
            return Err(invalid("missing origin target"));
        };
        if owner != subject
            || sequence < 0
            || usize::try_from(sequence).ok().is_none_or(|n| n > count)
        {
            return Err(invalid("invalid origin target, owner or sequence"));
        }
        let origin_kind = match (sequence, correction, origin.as_str()) {
            (0, None, "userManualEntry") => ManualOriginKind::Entry,
            (n, Some(c), "userManualCorrection") if n > 0 && n == c => ManualOriginKind::Correction,
            _ => return Err(invalid("origin kind and correction sequence disagree")),
        };
        let sequence =
            u32::try_from(sequence).map_err(|_| invalid("origin sequence exceeds range"))?;
        if positions
            .insert((target.clone(), sequence), origins.len())
            .is_some()
        {
            return Err(invalid("duplicate origin"));
        }
        origins.push(RepresentationOriginRecord {
            target_id: target,
            representation_sequence: sequence,
            origin_kind,
            sources: Vec::new(),
        });
    }
    let rows: Vec<SourceReferenceDatabaseRow> =
        sqlx::query_as(&format!("SELECT r.id, r.{column}, r.subject_id, r.representation_sequence, r.raw_user_turn_id, r.source_status, raw.subject_id FROM {references_table} r LEFT JOIN raw_user_turns raw ON raw.id = r.raw_user_turn_id ORDER BY r.{column}, r.representation_sequence, r.id"))
            .fetch_all(&mut **tx).await.map_err(PersistenceError::from)?;
    for (id, target, subject, sequence, raw_id, status, raw_owner) in rows {
        let sequence = u32::try_from(sequence).map_err(|_| invalid("invalid source sequence"))?;
        let Some(&index) = positions.get(&(target, sequence)) else {
            return Err(invalid("source lacks typed origin"));
        };
        if targets
            .get(origins[index].target_id.as_str())
            .map(|(owner, _)| *owner)
            != Some(subject.as_str())
        {
            return Err(invalid("source owner differs from origin"));
        }
        let deleted = match (status.as_str(), raw_id.as_ref(), raw_owner.as_deref()) {
            ("available", Some(_), Some(owner)) if owner == subject => false,
            ("deleted", None, None) => true,
            _ => return Err(invalid("invalid source status, identity or owner")),
        };
        if id.trim().is_empty() {
            return Err(invalid("blank source reference ID"));
        }
        origins[index].sources.push(SourceReferenceRecord {
            id,
            raw_user_turn_id: raw_id,
            deleted,
        });
    }
    Ok(origins)
}

pub(crate) async fn load_structured_provenance(
    tx: &mut Transaction<'_, Sqlite>,
    situations: &[(String, String, usize)],
    observations: &[(String, String, usize)],
    thoughts: &[(String, String, usize)],
) -> Result<StructuredProvenanceRecords, PersistenceError> {
    Ok(StructuredProvenanceRecords {
        situations: load_kind(tx, StructuredKind::Situation, situations).await?,
        observations: load_kind(tx, StructuredKind::Observation, observations).await?,
        thoughts: load_kind(tx, StructuredKind::Thought, thoughts).await?,
    })
}
