use super::*;

// ---------------------------------------------------------------------------
// Canvas (Phase 3)
// ---------------------------------------------------------------------------

/// C-MERGE (spec ch. 03, MG2 and MG3) on the phone: the threads the canvas
/// draws as lanes, in the store's order, each with its merge fields — the
/// thread it was merged into, that thread's name and the end date — so that
/// the phone shows an ended lane's mark and offers an ended thread for
/// nothing. What `canvas_load` returns as its `threads`.
///
/// Signature by the B1 test author; the body is the implementer's.
pub(crate) async fn thread_dtos(db: &dyn sovereign_db::GraphDB) -> Result<Vec<ThreadDto>, String> {
    let threads = db.list_threads().await.str_err()?;
    let mut out = Vec::with_capacity(threads.len());
    for t in threads {
        let id = t.id.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
        let (merged_into, merged_into_name, ended_at) = if t.is_ended() {
            (
                t.merged_into.clone(),
                Some(sovereign_db::merged_into_name(db, &t).await),
                t.ended_at.map(|e| e.to_rfc3339()),
            )
        } else {
            (None, None, None)
        };
        out.push(ThreadDto {
            id,
            name: t.name,
            description: t.description,
            created_at: t.created_at.to_rfc3339(),
            merged_into,
            merged_into_name,
            ended_at,
        });
    }
    Ok(out)
}

/// Bulk-load all data needed for the spatial canvas.
#[tauri::command]
pub async fn canvas_load(
    webview: tauri::Webview,
    state: State<'_, AppState>,
) -> Result<CanvasData, String> {
    state.require_unlocked(&webview).await?;
    tracing::info!("canvas_load: called from frontend");
    let docs = state.db.list_documents(None).await.str_err()?;
    tracing::info!("canvas_load: got {} documents from DB", docs.len());
    // C-DOC G32 (spec ch. 03; decided by the project owner, 2026-11-25): the
    // documents in the document service's one order, earliest first, each
    // with the time it is shown at, held to an ended thread's end date (MG2).
    // The phone draws each lane in this order and places each card at it.
    let docs = sovereign_docs::rows_in_time(docs, state.db.list_threads().await.str_err()?);
    let threads = thread_dtos(state.db.as_ref()).await?;
    let rels = state.db.list_all_relationships().await.str_err()?;
    let contacts = state.db.list_contacts().await.str_err()?;

    // Compute unread counts per contact from conversations
    let agg = aggregate_conversations(state.db.as_ref()).await?;
    let unread_by_contact = agg.unread_by_contact;
    let channels_by_contact = agg.channels_by_contact;

    // Batch-load all milestones (single query instead of N per-thread queries)
    let all_milestones = state.db.list_all_milestones().await.str_err()?;

    // Messages are loaded separately via canvas_load_messages (viewport-scoped)

    let result = Ok(CanvasData {
        documents: docs
            .into_iter()
            .map(|(d, shown_at)| {
                let id = d.id.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
                CanvasDocDto {
                    id,
                    title: d.title,
                    thread_id: d.thread_id,
                    is_owned: d.is_owned,
                    spatial_x: d.spatial_x,
                    spatial_y: d.spatial_y,
                    created_at: d.created_at.to_rfc3339(),
                    modified_at: d.modified_at.to_rfc3339(),
                    shown_at: shown_at.to_rfc3339(),
                    reliability_classification: d.reliability_classification,
                    reliability_score: d.reliability_score,
                    source_url: d.source_url,
                }
            })
            .collect(),
        threads,
        relationships: rels
            .into_iter()
            .map(|r| {
                let id = r.id.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
                let from = r.out.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
                let to = r.in_.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
                RelationshipDto {
                    id,
                    from_doc_id: from,
                    to_doc_id: to,
                    relation_type: format!("{:?}", r.relation_type),
                    strength: r.strength,
                }
            })
            .collect(),
        contacts: contacts
            .into_iter()
            .filter(|c| !c.is_owned)
            .map(|c| {
                let id = c.id.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
                let unread = unread_by_contact.get(&id).copied().unwrap_or(0);
                let channels: Vec<String> = channels_by_contact
                    .get(&id)
                    .map(|s| s.iter().cloned().collect())
                    .unwrap_or_default();
                ContactSummaryDto {
                    id,
                    name: c.name,
                    avatar: c.avatar,
                    unread_count: unread,
                    channels,
                }
            })
            .collect(),
        milestones: all_milestones
            .into_iter()
            .map(|m| {
                let id = m.id.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
                MilestoneDto {
                    id,
                    title: m.title,
                    timestamp: m.timestamp.to_rfc3339(),
                    thread_id: m.thread_id,
                    description: m.description,
                }
            })
            .collect(),
        messages: vec![],
    });
    tracing::info!("canvas_load: returning {} docs, {} threads, {} rels, {} contacts, {} milestones, {} messages",
        result.as_ref().map(|r| r.documents.len()).unwrap_or(0),
        result.as_ref().map(|r| r.threads.len()).unwrap_or(0),
        result.as_ref().map(|r| r.relationships.len()).unwrap_or(0),
        result.as_ref().map(|r| r.contacts.len()).unwrap_or(0),
        result.as_ref().map(|r| r.milestones.len()).unwrap_or(0),
        result.as_ref().map(|r| r.messages.len()).unwrap_or(0),
    );
    result
}

/// Update a document's spatial canvas position.
#[tauri::command]
pub async fn update_document_position(
    webview: tauri::Webview,
    state: State<'_, AppState>,
    id: String,
    x: f32,
    y: f32,
) -> Result<(), String> {
    state.require_unlocked(&webview).await?;
    state
        .db
        .update_document_position(&id, x, y)
        .await
        .str_err()
}

/// Load messages for a specific time range (viewport-scoped).
#[tauri::command]
pub async fn canvas_load_messages(
    webview: tauri::Webview,
    state: State<'_, AppState>,
    t_min: String,
    t_max: String,
    limit: Option<u32>,
) -> Result<Vec<CanvasMessageDto>, String> {
    state.require_unlocked(&webview).await?;
    let after = chrono::DateTime::parse_from_rfc3339(&t_min)
        .map_err(|e| format!("Invalid t_min: {e}"))?
        .with_timezone(&Utc);
    let before = chrono::DateTime::parse_from_rfc3339(&t_max)
        .map_err(|e| format!("Invalid t_max: {e}"))?
        .with_timezone(&Utc);

    let msgs = state.db
        .list_messages_in_time_range(after, before, limit.unwrap_or(200))
        .await
        .str_err()?;

    // Build conversation lookup for thread_id and contact resolution
    let conversations = state.db.list_conversations(None).await.str_err()?;
    let contacts = state.db.list_contacts().await.str_err()?;

    let owned_contact_ids: HashSet<String> = contacts
        .iter()
        .filter(|c| c.is_owned)
        .filter_map(|c| c.id.as_ref().map(sovereign_db::schema::thing_to_raw))
        .collect();

    // Map conversation_id → (thread_id, contact_id)
    let conv_map: std::collections::HashMap<String, (String, String)> = conversations
        .iter()
        .filter_map(|conv| {
            let conv_id = conv.id.as_ref().map(sovereign_db::schema::thing_to_raw)?;
            let thread_id = conv.linked_thread_id.as_ref()?;
            let contact_id = conv.participant_contact_ids
                .iter()
                .find(|pid| !owned_contact_ids.contains(*pid))
                .or_else(|| conv.participant_contact_ids.first())
                .cloned()
                .unwrap_or_default();
            Some((conv_id, (thread_id.clone(), contact_id)))
        })
        .collect();

    let result: Vec<CanvasMessageDto> = msgs
        .into_iter()
        .filter_map(|m| {
            let (thread_id, contact_id) = conv_map.get(&m.conversation_id)?;
            let mid = m.id.as_ref().map(sovereign_db::schema::thing_to_raw).unwrap_or_default();
            let subject = m.subject.unwrap_or_else(|| {
                let body = m.body.chars().take(30).collect::<String>();
                if m.body.len() > 30 { format!("{}...", body) } else { body }
            });
            Some(CanvasMessageDto {
                id: mid,
                conversation_id: m.conversation_id,
                thread_id: thread_id.clone(),
                contact_id: contact_id.clone(),
                subject,
                is_outbound: matches!(m.direction, MessageDirection::Outbound),
                sent_at: m.sent_at.to_rfc3339(),
            })
        })
        .collect();

    Ok(result)
}

