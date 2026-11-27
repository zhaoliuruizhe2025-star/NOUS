//! Task042: source-preserving composition, not a new evidence source or ontology.
use super::*;

pub(super) const ASSESSMENT: &str = "SYNTHESIS_EXACT_SCOPED_PROPOSITIONS";

pub(super) fn components<'a>(d: &'a Workspace, refs: &[String]) -> Vec<&'a EntryVersion> {
    refs.iter().filter_map(|id| d.versions.iter().find(|v| &v.version_id == id)).collect()
}

fn eligible(d: &Workspace, v: &EntryVersion) -> bool {
    latest(d, &v.entry_id).is_some_and(|x| x.version_id == v.version_id)
        && v.lifecycle_status == "ACTIVE" && v.statement.is_some()
        && v.authored_source_refs.is_empty()
        && components(d, &v.dependency_refs).is_empty()
        && d.authorizations.iter().any(|a| a.id == v.authorization_id && a.resulting_version_id.as_deref() == Some(&v.version_id))
        && v.evidence.iter().all(|e| e.valid)
        && v.evidence.iter().filter(|e| e.role == "SUPPORTING" && e.origin == "USER_VOLUNTEERED")
            .map(|e| &e.episode_id).collect::<HashSet<_>>().len() >= 2
        && !v.evidence.iter().any(|e| e.role != "SUPPORTING")
}

pub(super) fn proposal(d: &Workspace, refs: &[String], at: i64) -> Result<Proposal, PersistenceError> {
    if !(2..=6).contains(&refs.len()) || refs.iter().collect::<HashSet<_>>().len() != refs.len() {
        return Err(fail("Two to six distinct proposition versions required"));
    }
    let vs = components(d, refs);
    if vs.len() != refs.len() || !vs.iter().all(|v| eligible(d, v))
        || vs.iter().map(|v| &v.entry_id).collect::<HashSet<_>>().len() != vs.len() {
        return Err(fail("Only current evidence-backed independent entries can be composed"));
    }
    let first = vs[0];
    if !vs.iter().all(|v| v.statement == first.statement && v.scope == first.scope) {
        return Err(fail("Shared words or topics cannot establish a synthesis"));
    }
    // Distinct reported time ranges must overlap: never infer continuity across a gap.
    let from = vs.iter().map(|v| &v.temporal_scope.from).max().unwrap().clone();
    let through = vs.iter().map(|v| &v.temporal_scope.through).min().unwrap().clone();
    if from > through { return Err(fail("Different time contexts cannot establish continuity")); }
    let wanted: HashSet<_> = refs.iter().collect();
    if d.proposals.iter().any(|p| p.assessment == ASSESSMENT && components(d,&p.dependency_refs).iter().map(|v| &v.version_id).collect::<HashSet<_>>() == wanted) {
        return Err(fail("This exact composition already has a review history"));
    }
    let mut evidence = Vec::new();
    let mut seen = HashSet::new();
    let mut dependencies = refs.to_vec();
    for v in &vs {
        for e in &v.evidence {
            if seen.insert((e.source_id.clone(),e.semantic_node_id.clone(),e.role.clone())) { evidence.push(e.clone()); }
        }
        for id in &v.dependency_refs { if !dependencies.contains(id) { dependencies.push(id.clone()); } }
    }
    // Existing evidence identities are copied, never counted as additional episodes.
    Ok(Proposal { id:new_id(d,"proposal"), version:1, revision_type:"ADD".into(),
        statement:first.statement.clone(), scope:first.scope.clone(), temporal_scope:TemporalScope { from, through },
        assessment:ASSESSMENT.into(), status:"PENDING".into(), candidate_id:None,candidate_version:None,
        target_entry_id:None,target_version:None,evidence,
        unknowns:vec!["Only the shared claim and overlapping reported period are composed; no stable personality or unexamined history is inferred.".into()],
        dependency_refs:dependencies,authored_source_refs:vec![],created_at:at })
}

pub(super) fn fresh(d: &Workspace, refs: &[String]) -> bool {
    let vs=components(d,refs);
    !vs.is_empty() && vs.iter().all(|v| eligible(d,v))
}

/// Component IDs use the existing version dependency list. They are context, never CR evidence.
pub(super) fn reconcile(d: &mut Workspace, at: i64) -> bool {
    let bad: HashSet<String> = d.versions.iter().filter(|v| !components(d,&v.dependency_refs).is_empty() && !fresh(d,&v.dependency_refs)).map(|v| v.version_id.clone()).collect();
    let stale: HashSet<String> = d.proposals.iter().filter(|p| !components(d,&p.dependency_refs).is_empty() && !fresh(d,&p.dependency_refs)).map(|p| p.id.clone()).collect();
    let mut changed=false;
    for v in &mut d.versions {
        if bad.contains(&v.version_id) && v.lifecycle_status=="ACTIVE" { v.lifecycle_status="REVIEW_REQUIRED".into();v.updated_at=at;changed=true; }
    }
    for p in &mut d.proposals {
        if stale.contains(&p.id) && ["PENDING","DEFERRED"].contains(&p.status.as_str()) {p.status="INVALIDATED".into();changed=true;}
    }
    if changed { event(d,"SYNTHESIS_COMPONENT_CHANGED",vec![],None,None,"REVIEW_REQUIRED",at); }
    changed
}
