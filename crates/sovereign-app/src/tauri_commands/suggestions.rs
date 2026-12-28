use super::*;

// ---------------------------------------------------------------------------
// Memory consolidation — AI-suggested links
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct SuggestionDto {
    pub id: String,
    pub from_doc_id: String,
    pub from_title: String,
    pub to_doc_id: String,
    pub to_title: String,
    pub relation_type: String,
    pub strength: f32,
    pub rationale: String,
    pub source: String,
}

/// List all pending AI-suggested links.
#[tauri::command]
pub async fn list_pending_suggestions(
    webview: tauri::Webview,
    state: State<'_, AppState>,
) -> Result<Vec<SuggestionDto>, String> {
    state.require_unlocked(&webview).await?;
    let suggestions = state
        .db
        .list_pending_suggestions()
        .await
        .str_err()?;

    // SW5: a suggestion names its documents as shown, by the view the other
    // listings use, so it reads the same whether it came by this list or by
    // the event (decision made by Claude Fable 5.2 (2026-11-17), based on principles set by the project owner
    // (2026-11-14)).
    let docs = state.docs().await.ok();
    let shown = |id: String| {
        let docs = docs.clone();
        async move {
            match docs {
                Some(docs) => docs.read(&id).await.map(|v| v.labelled_title()).unwrap_or_default(),
                None => String::new(),
            }
        }
    };
    let mut dtos = Vec::new();
    for s in suggestions {
        let sugg_id = s.id_string().unwrap_or_default();
        let from_id = s.out.as_ref().map(|t| sovereign_db::schema::thing_to_raw(t)).unwrap_or_default();
        let to_id = s.in_.as_ref().map(|t| sovereign_db::schema::thing_to_raw(t)).unwrap_or_default();

        let from_title = shown(from_id.clone()).await;
        let to_title = shown(to_id.clone()).await;

        dtos.push(SuggestionDto {
            id: sugg_id,
            from_doc_id: from_id,
            from_title,
            to_doc_id: to_id,
            to_title,
            relation_type: s.relation_type.to_string(),
            strength: s.strength,
            rationale: s.rationale,
            source: format!("{:?}", s.source),
        });
    }
    Ok(dtos)
}

/// Accept an AI-suggested link (promotes to a real relationship).
#[tauri::command]
pub async fn accept_link_suggestion(
    webview: tauri::Webview,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    state.require_unlocked(&webview).await?;
    state
        .db
        .resolve_suggestion(&id, sovereign_db::schema::SuggestionStatus::Accepted)
        .await
        .str_err()?;

    let _ = state.orch_tx.send(OrchestratorEvent::LinkSuggestionResolved {
        suggestion_id: id,
        accepted: true,
    });
    Ok(())
}

/// Dismiss an AI-suggested link (will not be re-suggested).
#[tauri::command]
pub async fn dismiss_link_suggestion(
    webview: tauri::Webview,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    state.require_unlocked(&webview).await?;
    state
        .db
        .resolve_suggestion(&id, sovereign_db::schema::SuggestionStatus::Dismissed)
        .await
        .str_err()?;

    let _ = state.orch_tx.send(OrchestratorEvent::LinkSuggestionResolved {
        suggestion_id: id,
        accepted: false,
    });
    Ok(())
}

/// Manually trigger a consolidation cycle (for testing / debug).
#[tauri::command]
pub async fn trigger_consolidation(
    webview: tauri::Webview,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    state.require_unlocked(&webview).await?;
    let orch = state
        .orchestrator
        .as_ref()
        .ok_or_else(|| "Orchestrator not available".to_string())?;
    orch.consolidate_memory()
        .await
        .str_err()?;

    let count = state
        .db
        .list_pending_suggestions()
        .await
        .str_err()?
        .len();
    Ok(count as u32)
}

