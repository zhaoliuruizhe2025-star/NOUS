pub(crate) mod database_backup;
mod portable_export;
mod raw_user_turn;
mod structured_capture;
mod structured_correction;
mod structured_deletion;
mod structured_history;
#[cfg(test)]
mod structured_provenance_tests;

pub(crate) use database_backup::{create_database_backup_to_path, ArtifactError, BackupError};
pub(crate) use portable_export::{export_user_data_to_path, PortableExportError};
pub(crate) use raw_user_turn::{
    delete_raw_user_turn, load_raw_user_turns, submit_raw_user_turn, RawUserTurnError,
    SubmitRawUserTurnInput, BOOTSTRAP_SUBJECT_DISPLAY_NAME, BOOTSTRAP_SUBJECT_ID,
};

pub(crate) use structured_capture::{
    save_structured_capture_with_sources, ObservationCaptureInput, SaveStructuredCaptureInput,
    SavedStructuredCapture, SituationCaptureInput, StructuredCaptureError, ThoughtCaptureInput,
};
#[cfg(test)]
pub(crate) use structured_correction::correct_structured_record;
pub(crate) use structured_correction::{
    correct_structured_record_with_sources, CorrectionInput, StructuredCorrectionError,
};
pub(crate) use structured_deletion::{
    delete_structured_record, DeletionInput, StructuredDeletionError,
};
pub(crate) use structured_history::{
    load_structured_history, ProvenanceVersionView, StructuredHistory, StructuredHistoryError,
};
