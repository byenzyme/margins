#![cfg(feature = "recall")]

#[path = "support/fixture_generator.rs"]
mod fixture_generator;

/// Exact-phrase recall through the enzyme CLI returns the real source path.
#[test]
fn exact_phrase_recall_returns_actual_source_path() {
    let _guard = env_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let margins_home = tmp.path().join("margins-home");
    let vault = tmp.path().join("vault");
    std::fs::create_dir_all(margins_home.as_path()).unwrap();
    std::fs::create_dir_all(vault.join("projects")).unwrap();
    std::fs::write(
        vault.join("projects/source.md"),
        "# Source\nExact literal recall rescue: keeps the real project source visible.",
    )
    .unwrap();
    for i in 0..4 {
        std::fs::write(
            vault.join(format!("evidence-{i}.md")),
            format!(
                "# Project evidence {i}\n\n[[Projects]] background material about the adjacent planning topic \
                 covers discovery, preparation, implementation, measurement, review, ownership, \
                 coordination, decisions, constraints, risks, milestones, outcomes, priorities, \
                 tradeoffs, commitments, dependencies, timelines, experiments, feedback, \
                 documentation, validation, maintenance, communication, and delivery. This is \
                 independent substantive evidence record {i} for the selected project folder."
            ),
        )
        .unwrap();
    }
    let workspace =
        margins_workflows::workspace::create_workspace(&margins_home, "recall-test", None, &vault)
            .unwrap();
    std::env::set_var("MARGINS_HOME", &margins_home);
    std::env::remove_var("ENZYME_HOME");
    let _generator = fixture_generator::FixtureGenerator::start(&margins_home);

    margins::recall::provision_workspace_for_init(&workspace).unwrap();
    std::fs::create_dir_all(vault.join("unrelated")).unwrap();
    std::fs::write(
        vault.join("unrelated/created-after-index.md"),
        "# Later\nThis file proves recall lookup does not walk unrelated Markdown.",
    )
    .unwrap();
    let out = margins::recall::recall(
        &workspace,
        "Exact literal recall rescue keeps the real project source visible",
        None,
    )
    .unwrap();

    assert_eq!(out.status, "ok");
    let source_hit = out
        .results
        .iter()
        .find(|result| result.document_ref == "projects/source.md")
        .expect("literal retrieval must retain the exact project source alongside catalysts");
    assert_eq!(source_hit.source, "home");
    assert_eq!(
        source_hit.evidence,
        margins_workflows::integrations::EvidenceHandle::NativeMarkdown {
            path: workspace
                .home_dir
                .join("projects/source.md")
                .to_string_lossy()
                .into_owned(),
        }
    );
    assert_eq!(
        out.freshness.index.reason.as_deref(),
        Some("snapshot_freshness_unknown")
    );
    assert!(!out.freshness.stale);
}

#[test]
fn recall_without_readings_still_searches_declared_notes() {
    let _guard = env_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let margins_home = tmp.path().join("margins-home");
    let vault = tmp.path().join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(
        vault.join("interview.md"),
        "Devon needs concise handoff summaries with discoverable source calls.",
    )
    .unwrap();
    std::fs::write(
        vault.join("decision.md"),
        "Trailhead decided on one handoff summary per customer call.",
    )
    .unwrap();
    std::fs::write(
        vault.join("questions.md"),
        "Open question: should incomplete interviews show a confidence level?",
    )
    .unwrap();
    let workspace = margins_workflows::workspace::create_workspace(
        &margins_home,
        "recall-without-links",
        None,
        &vault,
    )
    .unwrap();
    std::env::set_var("MARGINS_HOME", &margins_home);
    std::env::remove_var("ENZYME_HOME");
    let _generator = fixture_generator::FixtureGenerator::start(&margins_home);

    // No readings: the engine's automatic selection chooses what to bridge
    // (here the home folder), and the declared notes stay recallable.
    let init = margins::recall::provision_workspace_for_init(&workspace).unwrap();
    assert_eq!(init.status, "ok", "{init:?}");
    let out = margins::recall::recall(
        &workspace,
        "What supports the handoff decision and what remains unresolved?",
        None,
    )
    .unwrap();
    assert_eq!(out.status, "ok");
    assert!(out
        .results
        .iter()
        .any(|hit| hit.document_ref == "decision.md"));
    assert!(out
        .results
        .iter()
        .any(|hit| hit.document_ref == "questions.md"));

    let exact = margins::recall::recall(
        &workspace,
        "Devon needs concise handoff summaries with discoverable source calls",
        Some("home"),
    )
    .unwrap();
    assert_eq!(exact.status, "ok");
    assert!(exact.results[0].document_ref == "interview.md");
}

#[test]
fn recall_missing_snapshot_does_not_create_or_migrate_state() {
    let _guard = env_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let margins_home = tmp.path().join("margins-home");
    let vault = tmp.path().join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(vault.join("note.md"), "# Note").unwrap();
    let workspace =
        margins_workflows::workspace::create_workspace(&margins_home, "recall-empty", None, &vault)
            .unwrap();
    std::env::set_var("MARGINS_HOME", &margins_home);
    std::env::remove_var("ENZYME_HOME");

    let out = margins::recall::recall(&workspace, "anything", None).unwrap();

    assert_eq!(out.status, "unavailable");
    assert_eq!(out.reason, "not_established");
    assert!(!workspace.recall_path().exists());
}

/// Hybrid recall works directly from the index without failing closed when
/// catalysts are absent (both with no generator and when a generator is
/// configured while entities still await catalysts), surfaces catalyst
/// annotations once generated, and preserves `--source` filtering.
#[test]
fn hybrid_recall_works_without_catalysts_annotates_when_present_and_filters_by_source() {
    let _guard = env_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let margins_home = tmp.path().join("margins-home");
    let home = tmp.path().join("home");
    let reference = tmp.path().join("reference");
    std::fs::create_dir_all(&margins_home).unwrap();
    std::fs::create_dir_all(home.join("projects")).unwrap();
    std::fs::create_dir_all(&reference).unwrap();
    for i in 0..4 {
        std::fs::write(
            home.join(format!("projects/atlas-{i}.md")),
            format!(
                "# Atlas {i}\n\n[[Atlas]] project review {i} covers discovery, preparation, \
                 implementation, measurement, ownership, coordination, decisions, constraints, \
                 risks, milestones, outcomes, priorities, tradeoffs, commitments, dependencies, \
                 timelines, feedback, documentation, validation, and delivery."
            ),
        )
        .unwrap();
    }
    std::fs::write(
        reference.join("atlas-reference.md"),
        "# Atlas Reference\n\nExternal reference handbook for Atlas architecture and milestones.",
    )
    .unwrap();

    let mut workspace =
        margins_workflows::workspace::create_workspace(&margins_home, "hybrid-test", None, &home)
            .unwrap();
    margins_workflows::workspace::add_source(
        &mut workspace,
        "reference",
        margins_workflows::workspace::WorkspaceBinding::NativeMarkdown {
            path: reference.clone(),
            role: margins_workflows::workspace::SourceRole::Reference,
            note_folder: None,
        },
    )
    .unwrap();
    std::env::set_var("MARGINS_HOME", &margins_home);
    std::env::remove_var("ENZYME_HOME");

    // 1. Index without a generator: no catalysts, recall still serves hybrid hits.
    let init = margins::recall::provision_workspace_for_init(&workspace).unwrap();
    assert_eq!(init.status, "index_only", "{init:?}");
    let no_gen = margins::recall::recall(&workspace, "Atlas architecture milestones", None).unwrap();
    assert_eq!(no_gen.status, "ok");
    assert_eq!(no_gen.reason, "catalysts_not_set_up");
    assert_eq!(no_gen.search_strategy, "hybrid");
    assert!(!no_gen.results.is_empty());
    assert!(no_gen.top_contributing_catalysts.is_empty());

    // 2. Configure a generator without running init yet (entities still await
    // catalysts): hybrid recall must NOT fail closed.
    let _generator = fixture_generator::FixtureGenerator::start(&margins_home);
    let pending = margins::recall::recall(&workspace, "Atlas project review", None).unwrap();
    assert_eq!(pending.status, "ok");
    assert_eq!(pending.reason, "hybrid");
    assert_eq!(pending.search_strategy, "hybrid");
    assert!(!pending.results.is_empty());

    // 3. Build catalysts: recall still uses hybrid strategy and surfaces
    // catalyst annotations when linked.
    let init_with_catalysts = margins::recall::provision_workspace_for_init(&workspace).unwrap();
    assert_eq!(init_with_catalysts.status, "ok", "{init_with_catalysts:?}");
    assert!(init_with_catalysts.catalysts > 0, "{init_with_catalysts:?}");
    let annotated = margins::recall::recall(&workspace, "Atlas project review", None).unwrap();
    assert_eq!(annotated.status, "ok");
    assert_eq!(annotated.reason, "hybrid");
    assert_eq!(annotated.search_strategy, "hybrid");
    assert!(!annotated.results.is_empty());
    assert!(
        !annotated.top_contributing_catalysts.is_empty(),
        "catalysts present in index should annotate hybrid recall results"
    );
    assert!(
        annotated
            .results
            .iter()
            .any(|hit| hit.via_catalyst_id.is_some() && hit.via_catalyst_text.is_some()),
        "linked hits should carry catalyst provenance"
    );

    // 4. `--source` filtering restricts hits and `top_contributing_catalysts`
    // to the requested source.
    let filtered =
        margins::recall::recall(&workspace, "Atlas architecture milestones", Some("reference"))
            .unwrap();
    assert_eq!(filtered.status, "ok");
    assert_eq!(filtered.search_strategy, "hybrid");
    assert!(!filtered.results.is_empty());
    assert!(filtered.results.iter().all(|hit| hit.source == "reference"));
    assert!(filtered
        .results
        .iter()
        .any(|hit| hit.document_ref == "reference/atlas-reference.md"));
    let surviving_catalyst_ids: std::collections::BTreeSet<&str> = filtered
        .results
        .iter()
        .filter_map(|hit| hit.via_catalyst_id.as_deref())
        .collect();
    assert_eq!(
        filtered
            .top_contributing_catalysts
            .iter()
            .map(|catalyst| catalyst.id.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        surviving_catalyst_ids,
        "top_contributing_catalysts must only include catalysts referenced by surviving filtered hits"
    );
}

fn env_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
}
