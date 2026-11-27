// Task058 reuses the Task056 synthetic family; no new relation algorithm or runtime API.
#[test]
fn task058_reflection_reads_and_formal_correction_receipt() {
    run(async {
        let mut f = Fixture::version(14).await;
        crate::native_grounding_qa::seed(&f.db).await.unwrap();
        let before = crate::concept_memory::discover(&f.db).await.unwrap();
        assert!(before["base"]["candidates"].as_array().unwrap().iter().any(|c| c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE"));
        let repeated = crate::concept_memory::discover(&f.db).await.unwrap();
        assert_eq!(before, repeated);
        crate::native_grounding_qa::correct(&f.db).await.unwrap();
        f.restart().await;
        let after = crate::concept_memory::discover(&f.db).await.unwrap();
        assert!(!after["base"]["candidates"].as_array().unwrap().iter().any(|c| c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE"));
        assert_eq!(sqlx::query_scalar::<_, i64>("SELECT revision FROM self_model_revision_workspace WHERE id=1").fetch_one(f.db.pool()).await.unwrap(),0);
        assert_eq!(sqlx::query_scalar::<_, String>("PRAGMA integrity_check").fetch_one(f.db.pool()).await.unwrap(),"ok");
        if std::env::var("NOUS_TASK058_RECEIPT").as_deref() == Ok("1") {
            use std::io::Write;
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("work/task058/native-receipt.json");
            let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(path).unwrap();
            file.write_all(json!({"source":"RUST_SCHEMA14_FORMAL_TRANSACTIONS","before":before,"after":after}).to_string().as_bytes()).unwrap();
        }
        f.close().await;
    });
}
