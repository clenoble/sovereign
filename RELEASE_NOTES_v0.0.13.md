# Sovereign GE v0.0.13 — the consolidation release

*Your data, your rules.* v0.0.13 consolidates: your images and videos move into Sovereign's encrypted
store, a merged thread is kept with its end date, a failed login says what failed, and the desktop's
questions and setup can be heard and answered from the keyboard.
<!-- no-claim -->

**Update every device you pair.** Until every device runs v0.0.13, documents do not sync between a
v0.0.12 device and a v0.0.13 one; threads and the other data still do. Update every device before you
merge threads.
<!-- no-claim -->

## While your devices run different versions

- **Documents do not sync between a v0.0.13 device and a v0.0.12 one**, whichever side starts; threads
  and the other data keep syncing. Documents written on the older device stay there until it is
  updated, then sync as usual.
  <!-- test: crates/sovereign-p2p/tests/wire_version_2.rs::wire12_v2_starting_a_round_with_a_v1_peer_exchanges_no_document -->
  <!-- test: crates/sovereign-p2p/tests/wire_version_2.rs::wire12_a_request_with_no_version_is_refused_for_documents_and_rows_still_sync -->
  <!-- test: crates/sovereign-p2p/tests/wire_version_2.rs::wire12_document_requests_built_by_v0_0_12_decode_with_no_version -->
  <!-- test: crates/sovereign-p2p/tests/wire_version_2.rs::wire12_a_request_with_this_builds_version_is_served_and_applied -->
- **The updated device names the device to update**, in a notice and in the status bar.
  <!-- test: frontend/src/lib/components/SyncAlerts.svelte.test.ts::names a device on an older version in a status notice -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §1 -->

## Your images and videos

- **Images and videos your documents point to are copied once into Sovereign's encrypted store**, at
  the first unlock after the update. The originals stay where they are. The copy runs in the
  background; it takes disk space, and time on that first launch.
  <!-- test: crates/sovereign-docs/tests/media_store_copy.rs::store_migration_pass_leaves_no_outside_path -->
  <!-- test: crates/sovereign-docs/tests/media_store_copy.rs::store_inserting_a_medium_copies_it_into_the_store -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §2 -->
- **A notice says how many were copied and how many could not be**, and that the list of what was not
  copied is kept, encrypted, on this device. It names no file and no document.
  <!-- test: crates/sovereign-docs/tests/media_store_copy.rs::store_the_notice_after_the_pass_counts_and_names_no_path_and_no_title -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §2 -->

## Questions that wait for your answer

- **On the desktop, a question that ends by itself comes above every other window** (an action the
  assistant asks you to approve, or a decision on a suspected injection), and only one is asked at a
  time: the second waits until the first has ended, and its time starts then.
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11a_the_confirmation_is_on_top_of_every_other_window_in_the_tree -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11a_the_injection_prompt_is_on_top_of_every_other_window_in_the_tree -->
  <!-- test: crates/sovereign-ai/src/orchestrator_one_question_tests.rs::at13_an_injection_question_waits_while_a_confirmation_is_shown -->
  <!-- test: crates/sovereign-ai/src/orchestrator_one_question_tests.rs::at13_a_confirmation_waits_while_an_injection_question_is_shown -->
  <!-- test: crates/sovereign-ai/src/orchestrator_one_question_tests.rs::at13_a_confirmation_that_waited_its_turn_counts_its_deadline_from_its_sending -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11g_the_page_is_hidden_under_every_window_of_sq11a -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11g_the_web_view_follows_the_one_answer_and_is_kept_while_hidden -->
- **On the desktop, only the window on top answers.** Typed keys and clicks no longer reach what is
  under a dialog, and Ctrl+F opens Search from the workspace only. Zooming still works under any
  window.
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11d_a_letter_typed_while_the_confirmation_is_on_top_does_not_reach_the_composer_under_it -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11a_a_click_reaches_the_window_with_a_deadline_and_not_the_one_under_it -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11d_ctrl_f_under_a_window_opens_no_search -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11d_the_zoom_reaches_the_shell_under_every_window -->
- **On the desktop, the assistant's confirmation closes at the deadline the assistant set**, and your
  answer goes to the request on screen, never to another one.
  <!-- test: crates/sovereign-shell/src/at6_shell_tests.rs::at6_the_modal_closes_at_the_carried_deadline_less_its_margin -->
  <!-- test: crates/sovereign-shell/src/at6_shell_tests.rs::at6_an_answer_is_bound_to_the_request_of_the_prompt_on_screen -->
  <!-- test: crates/sovereign-shell/src/at6_shell_tests.rs::at6_the_shell_sends_decisions_bound_to_their_proposal -->
- **On the desktop, closing the pairing window ends its offer**, by « Done », a click outside, Escape
  or Enter.
  <!-- test: crates/sovereign-shell/src/pairing_close_tests.rs::po1_done_closes_the_window_and_ends_the_offer -->
  <!-- test: crates/sovereign-shell/src/pairing_close_tests.rs::po1_a_click_outside_closes_the_window_and_ends_the_offer -->
  <!-- test: crates/sovereign-shell/src/pairing_close_tests.rs::po1_the_closing_gesture_of_the_keys_ends_the_offer -->
  <!-- test: crates/sovereign-shell/src/pairing_close_tests.rs::po1_nothing_else_in_the_shell_closes_the_pairing_window -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_pairing_escape_closes_as_today -->

## Logging in

- **A failed login says what failed**, on the desktop and in the app. « Invalid password » now means
  a wrong password only. Otherwise you read « Your password could not be checked: … This is not a
  wrong password. » or « Your password is right, but your account could not be opened: … », with the
  cause.
  <!-- test: crates/sovereign-shell/src/login_errors_tests.rs::a_wrong_password_reads_invalid_password -->
  <!-- test: crates/sovereign-shell/src/login_errors_tests.rs::a_derivation_that_fails_reads_that_the_password_could_not_be_checked -->
  <!-- test: crates/sovereign-shell/src/login_errors_tests.rs::the_right_password_whose_keys_do_not_unwrap_reads_that_the_password_is_right -->
  <!-- test: crates/sovereign-app/src/login_errors_app_tests.rs::a_wrong_password_reads_invalid_password_and_is_counted -->
  <!-- test: crates/sovereign-app/src/login_errors_app_tests.rs::a_derivation_that_fails_reads_that_the_password_could_not_be_checked_and_is_not_counted -->
  <!-- test: crates/sovereign-app/src/login_errors_app_tests.rs::the_right_password_whose_keys_do_not_unwrap_reads_that_it_is_right_and_is_not_counted -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §6 -->
- **On the desktop, a database that will not open says why**, names no file of your data folder, and
  reads the same for both personas.
  <!-- test: crates/sovereign-shell/src/login_errors_tests.rs::a_locked_persona_database_says_why_names_no_file_and_reads_the_same_for_both_personas -->
  <!-- test: crates/sovereign-shell/src/login_errors_tests.rs::an_unopenable_persona_database_says_why_names_no_file_and_reads_the_same_for_both_personas -->
  <!-- test: crates/sovereign-shell/src/login_errors_tests.rs::two_different_database_failures_keep_two_different_causes -->
- **In the app, only a wrong password counts toward the lockout**, and a screen reader is told of the
  failure.
  <!-- test: frontend/src/lib/components/LoginScreen.login-errors.svelte.test.ts::errors that are not a wrong password, between wrong passwords, do not move the count -->
  <!-- test: frontend/src/lib/components/LoginScreen.login-errors.svelte.test.ts::« Invalid password » counts, each time -->
  <!-- test: frontend/src/lib/components/LoginScreen.login-errors.svelte.test.ts::each of the three sentences, once shown, is inside an element with role="alert" -->
- **In the app, a password manager can keep and fill your main password.** The duress password, the
  canary phrase and the keystroke sample are never filled.
  <!-- test: frontend/src/lib/components/OnboardingWizard.autocomplete.svelte.test.ts::C9: the password step’s two inputs say new-password -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.autocomplete.svelte.test.ts::C9: the login’s password input says current-password, and the keyboard changes nothing -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.autocomplete.svelte.test.ts::C9: the keystroke sample input says autocomplete off -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.show.svelte.test.ts::K5: both duress inputs, masked and shown -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.show.svelte.test.ts::K5: both canary inputs, masked and shown -->
- **In the app, the duress password step says what a password manager means for it**: one on the
  device may offer the main password at unlock and offer to save the duress one, so whoever relies on
  a duress password keeps both out of it. A screen reader reads the sentence with the duress password
  field.
  <!-- test: frontend/src/lib/components/OnboardingWizard.duress-manager.svelte.test.ts::shows the sentence on the duress step, fields empty -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.duress-manager.svelte.test.ts::is the duress password field’s accessible description -->

## Merging threads

- **A merged thread is kept, with an end date.** Its lane stops at the merge and shows « merged into
  '…' on … », on the desktop and on the phone. Its documents stay in it, and no document moves.
  <!-- test: crates/sovereign-ai/src/orchestrator_b1_merge_tests.rs::mg1_an_approved_merge_moves_nothing_and_says_so -->
  <!-- test: crates/sovereign-shell/src/b1_merge_tests.rs::mg2_an_ended_lane_ends_at_its_end_date -->
  <!-- test: crates/sovereign-shell/src/b1_merge_tests.rs::mg2_the_ended_lanes_accessibility_label_carries_its_mark_after_its_name -->
  <!-- test: crates/sovereign-app/src/b1_merge_tests.rs::mg2_the_phone_is_given_each_threads_merge -->
  <!-- test: frontend/src/lib/components/mobile/b1Merge.svelte.test.ts::the lane header names the ended lane and shows « merged into … on … » -->
- **A merged thread takes no new document.** On the desktop, a document dropped on its lane goes to
  the thread it was merged into, with a notice that says so. Neither host offers it to receive a
  document.
  <!-- test: crates/sovereign-shell/src/b1_merge_tests.rs::mg3_a_drop_on_an_ended_lane_goes_to_its_live_end_with_a_notice -->
  <!-- test: crates/sovereign-shell/src/b1_merge_tests.rs::mg3_new_document_is_not_offered_on_an_ended_lane -->
  <!-- test: crates/sovereign-shell/src/b1_merge_tests.rs::mg3_the_thread_choosers_never_offer_an_ended_thread -->
  <!-- test: frontend/src/lib/components/mobile/b1Merge.svelte.test.ts::the card menu’s « Move to Thread » does not list it -->
  <!-- test: frontend/src/lib/components/mobile/b1Merge.svelte.test.ts::the « + » is not shown on the ended lane, and is on a live lane -->
- **A merge is undone by asking the assistant**, naming the thread, at any time and from any device,
  after a restart too.
  <!-- test: crates/sovereign-ai/src/orchestrator_b1_merge_tests.rs::mg5_the_undo_by_name_outlives_a_restart -->
  <!-- test: crates/sovereign-ai/src/orchestrator_b1_merge_tests.rs::mg5_the_undo_is_refused_when_the_thread_is_not_ended -->
  <!-- test: crates/sovereign-p2p/tests/b1_merge_sync.rs::mg5_an_undo_made_on_the_other_device_travels -->
- **Merging no longer always asks.** Since a merge can be undone, it is an ordinary change, as a
  rename is: once you have approved enough merges, the assistant may merge without asking, and the
  merge keeps its undo. Approvals counted before v0.0.13 do not count.
  <!-- test: crates/sovereign-ai/src/orchestrator_b1_merge_tests.rs::mg6_a_merge_approved_by_earned_trust_runs_and_keeps_its_undo -->
  <!-- test: crates/sovereign-ai/src/orchestrator_b1_merge_tests.rs::mg6_the_approvals_counted_while_merge_was_level_5_do_not_count -->
- **A merge reaches your other v0.0.13 devices**, and a rename made on a v0.0.12 device never undoes
  it.
  <!-- test: crates/sovereign-p2p/tests/b1_merge_sync.rs::mg4_the_merge_and_its_stamp_travel_between_two_v0013_devices -->
  <!-- test: crates/sovereign-p2p/tests/b1_merge_sync.rs::mg4_a_rename_from_a_v0012_peer_never_undoes_the_merge -->

## The on-device assistant

- **"Restore" brings back the version you name**: the previous one, or the one at a date and time as
  History shows it. When that date has several versions, or none, nothing is restored and the
  assistant lists them. A title containing "to" can be restored.
  <!-- test: crates/sovereign-ai/src/orchestrator_c1_restore_tests.rs::rv1_no_version_named_restores_the_previous_one -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c1_restore_tests.rs::rv1_a_date_and_time_restores_that_version -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c1_restore_tests.rs::rv1_a_date_with_several_versions_lists_them_and_restores_nothing -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c1_restore_tests.rs::rv1_a_day_with_no_version_says_so -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c1_restore_tests.rs::rv2_a_title_containing_to_is_restored_whole -->
- **After the assistant could not find what you named, any change it then tries in the same request
  is shown to you first**, with the reason, even one it would usually make without asking.
  <!-- test: crates/sovereign-ai/src/orchestrator_c4_retry_tests.rs::rt2_after_a_no_match_a_trusted_write_is_shown -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c4_retry_tests.rs::rt2_every_write_in_the_rest_of_the_turn_is_shown -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c4_retry_tests.rs::rt4_the_proposal_says_why -->
- **In a direct request, if what an action names changes before you approve it, it is proposed again**; if it was deleted
  meanwhile, the action is refused and says so.
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at4_rename_reproposed_when_target_renamed_meanwhile -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at4_move_reproposed_when_document_edited_meanwhile -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at4_target_deleted_meanwhile_is_refused_and_said_gone -->
- **Asked to create a document without naming a thread, the assistant asks which one**, and creates
  nothing until you say.
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at10_direct_create_document_without_thread_asks_and_creates_nothing -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at10_chat_create_document_without_thread_creates_nothing -->
- **A rename keeps the new name as you wrote it**, "The Archives" included, and the proposal shows it
  in quotes. When several threads match, they are listed with their creation date in local time.
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at12_rename_keeps_a_leading_article_in_the_new_name -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at11_ambiguous_threads_dated_in_local_time -->
- **Find & replace and Duplicate, asked in a conversation, are proposed and run**; the assistant names
  the skill it runs. It no longer offers to export a document.
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at9_document_skill_proposed_at_level_3_with_its_target -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at9_duplicate_skill_proposed_at_level_3 -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lh_tests.rs::at9_export_is_withdrawn_from_the_assistant -->
- **Adopting a document from outside always asks**, whatever trust the assistant has earned.
  <!-- test: crates/sovereign-ai/src/orchestrator_adopt_trust_tests.rs::adopt_shows_its_proposal_whatever_the_trust_earned -->
- **A document whose title holds personal data is found** whether you type the value or the label
  Sovereign shows, and the assistant's replies show the label. Titles the assistant's tools read reach
  the model with personal data masked.
  <!-- test: crates/sovereign-ai/src/orchestrator_tpii_tests.rs::tp1_typed_shown_and_stored_forms_each_find_the_document -->
  <!-- test: crates/sovereign-ai/src/orchestrator_tpii_tests.rs::tp3_the_search_reply_shows_titles_with_labels -->
  <!-- test: crates/sovereign-ai/src/orchestrator_tool_mask_tests.rs::a_read_tools_close_titles_reach_the_model_masked -->
- **What you click acts on what is drawn there**, even after the lanes were reordered or reloaded: a
  lane's label, a document window and a skills menu row on the desktop, and the lane a new document
  goes to on the phone.
  <!-- test: crates/sovereign-shell/src/at8_identity_tests.rs::at8_a_label_press_names_the_thread_drawn_there_after_a_reorder -->
  <!-- test: crates/sovereign-shell/src/at8_identity_tests.rs::at8_a_document_window_opens_the_same_document_after_a_reload -->
  <!-- test: crates/sovereign-shell/src/at8_identity_tests.rs::at8_a_skills_menu_row_runs_the_skill_it_names_after_a_reload -->
  <!-- test: frontend/src/lib/components/mobile/Fab.at8.svelte.test.ts::after a reload adds a thread before the lane picked, the new document goes in that lane -->

## History

- **On the phone, History says when it cannot read a version**, instead of "No saved versions yet".
  The version stays in its place, and is not offered for restore.
  <!-- test: frontend/src/lib/components/mobile/MobileHistory.c5.svelte.test.ts::says the sentence in their place, never "No saved versions yet" -->
  <!-- test: frontend/src/lib/components/mobile/MobileHistory.c5.svelte.test.ts::its preview is the backend’s sentence, and "Use this version" is not offered -->
  <!-- test: crates/sovereign-app/src/c5_history_tests.rs::one_version_that_cannot_be_read_stays_in_its_place_said_never_its_ciphertext -->
- **On the phone, History names each device by its name, and each version by its local time**, never
  by a technical id; restoring the version that is already the current one says so.
  <!-- test: frontend/src/lib/components/mobile/MobileHistory.hn.svelte.test.ts::each row says the words the backend gives, and its local time -->
  <!-- test: frontend/src/lib/components/mobile/MobileHistory.hn.svelte.test.ts::never the peer id, the commit id, or the raw time -->
  <!-- test: crates/sovereign-app/src/hn_phone_tests.rs::hn1_a_device_is_named_by_its_name_never_its_id -->
  <!-- test: crates/sovereign-app/src/hn_phone_tests.rs::hn4_restoring_the_current_version_says_so_and_writes_nothing -->
- **On the desktop, a version that cannot be read stays in its place and says so**, with no "Use this
  version". Each row's time is in local time, the row kept before a restore names the version by its
  time, and restoring the current version says so.
  <!-- test: crates/sovereign-shell/src/c5_history_desktop_tests.rs::hr4_the_row_stays_in_its_place_and_says_the_sentence -->
  <!-- test: crates/sovereign-shell/src/c5_history_desktop_tests.rs::hr4_use_this_version_is_not_offered_for_it_and_kept_for_the_others -->
  <!-- test: crates/sovereign-shell/src/history_names_desktop_tests.rs::hn2_a_rows_own_time_is_local_and_matches_how_it_is_named -->
  <!-- test: crates/sovereign-shell/src/history_names_desktop_tests.rs::hn2_hn3_a_restore_names_the_version_by_its_time -->
  <!-- test: crates/sovereign-shell/src/history_names_desktop_tests.rs::hn4_restoring_the_current_version_says_so_and_writes_nothing -->

## Sync and pairing

- **When sync stops, Sovereign says so**: « Sync stopped » in the status line, and once a notice with
  « Restart sync », on the desktop and in the app. Nothing restarts it by itself, and a restart that
  fails says why.
  <!-- test: crates/sovereign-shell/src/csup_tests.rs::su2_the_shell_says_sync_stopped_in_its_status_line_and_once_as_a_notice -->
  <!-- test: crates/sovereign-shell/src/csup_tests.rs::su2_a_restart_that_fails_says_so_with_its_reason -->
  <!-- test: crates/sovereign-shell/src/csup_tests.rs::su3_the_stop_s_path_starts_no_node -->
  <!-- test: frontend/src/lib/stores/syncStopped.svelte.test.ts::says « Sync stopped » in its status line, and once the notice, with the gesture -->
  <!-- test: frontend/src/lib/stores/syncStopped.svelte.test.ts::says a restart that fails, with its reason, and keeps the gesture -->
  <!-- test: crates/sovereign-app/tests/csup_call_sites.rs::su3_the_app_s_stop_path_starts_no_node -->
- **When a device joins under a name one of your paired devices already has**, Sovereign asks
  « Replace it » or « Keep both », on the desktop and in the app, and replaces nothing before you
  answer. Pairing a device again replaces its old record.
  <!-- test: crates/sovereign-shell/src/same_name_tests.rs::pr2_joining_under_a_held_name_asks_which -->
  <!-- test: crates/sovereign-shell/src/same_name_tests.rs::pr1_pr2_replace_it_leaves_one_record_and_drops_the_old_key -->
  <!-- test: crates/sovereign-shell/src/same_name_tests.rs::pr2_keep_both_keeps_both -->
  <!-- test: frontend/src/lib/components/PairQrPanel.c3.svelte.test.ts::asks « Replace it » or « Keep both », naming the device, and replaces nothing before she answers -->
  <!-- test: crates/sovereign-app/src/c3_same_name_tests.rs::pr1_pr2_replace_it_leaves_one_record_and_drops_the_old_key -->
- **Restoring a previous value says when it fails**, a thread another device deleted included, and
  changes nothing; when sync has not answered yet, it says it may still be restored, never « Not
  restored ».
  <!-- test: crates/sovereign-p2p/src/sync_service/tests/restore_said_tests.rs::c2_a_peer_deleted_thread_that_cannot_come_back_is_said -->
  <!-- test: crates/sovereign-p2p/src/sync_service/tests/restore_said_tests.rs::c2_a_failure_is_a_notice_that_names_the_row -->
  <!-- test: crates/sovereign-p2p/src/sync_service/tests/restore_said_tests.rs::c2_a_restore_that_answers_late_is_not_said_as_not_restored -->
- **When the alerts, the documents whose thread was deleted or the unreadable documents cannot be
  read, Sovereign says so** in their place, on the desktop and in the app, instead of showing none.
  <!-- test: crates/sovereign-shell/src/could_not_check_tests.rs::the_alerts_that_cannot_be_read_are_said_in_their_place -->
  <!-- test: crates/sovereign-shell/src/could_not_check_tests.rs::the_documents_whose_thread_was_deleted_that_cannot_be_read_are_said_in_their_place -->
  <!-- test: frontend/src/lib/components/SyncAlerts.couldNotCheck.svelte.test.ts::the alerts: the sentence where the alerts would be, never "No alerts." -->
  <!-- test: crates/sovereign-app/src/could_not_check_tests.rs::the_commands_run_the_tested_listings_after_the_session_check -->

## Personal data in your documents

- **On the desktop, Sovereign looks for personal data in your documents after you log in and after
  each sync.** Each value it finds is replaced by its token, as a save does, and marked « PII
  suspected - TBC » until you confirm or dismiss it.
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw1_sw6_the_login_sweeps_and_says_the_signal_after_its_other_notices -->
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw1_a_sync_round_is_followed_by_a_sweep -->
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw5_the_window_groups_by_type_and_says_the_state_in_words -->
- **What waits for review is counted, never pushed at you**: a count in the status bar on the desktop
  and in words on the phone, and a notice at login when more wait than at the last one. No window
  opens by itself.
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw6_the_status_bar_counts_what_waits -->
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw6_the_login_notice_says_how_much_more -->
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw6_no_login_notice_when_the_queue_has_not_grown -->
  <!-- test: frontend/src/lib/components/mobile/MobilePiiLabels.svelte.test.ts::says the count in words while suspected values wait -->
  <!-- test: frontend/src/lib/components/PiiLoginNotice.svelte.test.ts::says the notice in a status region, then OK closes it -->
- **The review groups values by type.** You confirm or dismiss one value, or several selected at
  once; never a whole type in one gesture.
  <!-- test: frontend/src/lib/components/PiiReviewGroups.svelte.test.ts::groups the records under a heading per type -->
  <!-- test: frontend/src/lib/components/PiiReviewGroups.svelte.test.ts::selects several records and dismisses them in one gesture -->
  <!-- test: frontend/src/lib/components/PiiReviewGroups.svelte.test.ts::offers no gesture on a whole type -->
- **Personal data in a title is shown by its label on the phone too**, and in the phone's reader. The
  phone's edit box still shows the stored form, and says so.
  <!-- test: crates/sovereign-shell/src/c_sweep_shell_tests.rs::sw5_a_card_shows_a_token_as_its_label -->
  <!-- test: frontend/src/lib/components/mobile/MobilePiiLabels.svelte.test.ts::in the reader: the preview, the title and the accessible name -->
  <!-- test: frontend/src/lib/components/mobile/MobileEditBoxMarks.svelte.test.ts::shows when the body holds a token, and not without one; the box keeps the stored form -->
- **A review made on another device is taken only when its time is written as a review writes it and
  is not later than the bound every synced time has**; otherwise the review on this device stands. A
  review of the past, or within the bound, travels as before.
  <!-- test: crates/sovereign-p2p/tests/c_sweep_review_stamp_bound.rs::sw5_a_stamp_not_in_the_reviews_form_is_ignored -->
  <!-- test: crates/sovereign-p2p/tests/c_sweep_review_stamp_bound.rs::sw5_a_stamp_beyond_the_bound_on_future_times_is_ignored -->
  <!-- test: crates/sovereign-p2p/tests/c_sweep_review_stamp_bound.rs::sw5_a_review_in_the_past_still_travels -->
  <!-- test: crates/sovereign-p2p/tests/c_sweep_review_stamp_bound.rs::sw5_a_review_within_the_bound_travels -->

## Threads that share a name

- **In the app, when a skill such as the daily journal needs a thread whose name two of your threads
  share, it asks which one, once**, listing each with its documents and its creation date, and
  remembers your answer. Until v0.0.13 it refused for good.
  <!-- test: frontend/src/lib/components/DocumentPanel.fc.svelte.test.ts::asks which, listing each with its documents and its creation date, and runs nothing more -->
  <!-- test: frontend/src/lib/components/DocumentPanel.fc.svelte.test.ts::her answer is remembered, then the skill runs again on the same document -->
  <!-- test: crates/sovereign-app/src/fc_hosts_tests.rs::fc1_the_journal_answers_the_question_and_writes_nothing -->
  <!-- test: crates/sovereign-app/src/fc_hosts_tests.rs::fc2_the_journal_runs_again_into_the_thread_chosen -->

## The assistant's conversation log

- **A conversation log from before encryption is set aside at the first login of v0.0.13**, kept on
  disk, and a new one starts. The assistant no longer remembers those conversations; the notice says
  so, and asking the assistant what happened to the log explains it. Only installs older than v0.0.9
  meet it.
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_v2_tests.rs::a_log_written_only_in_plaintext_before_encryption_is_quarantined_not_carried -->
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_tests.rs::the_quarantine_notice_asks_the_person_to_ask_the_assistant -->
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_v3_tests.rs::asked_in_the_chat_the_diagnosis_reaches_the_model_and_nothing_of_the_log_does -->
  <!-- test: crates/sovereign-shell/src/clog_login_tests.rs::the_log_is_checked_at_login_before_the_assistant_is_used -->
- **A log in v0.0.12's format that holds entries where its record says it was empty is set aside**, as
  a log that does not verify, and none of its turns is carried. An empty one still passes.
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_r5_tests.rs::r5_a_v0012_log_with_entries_under_an_anchor_of_count_0_is_quarantined_not_carried -->
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_r5_tests.rs::r5_one_entry_under_an_anchor_of_count_0_is_enough_to_fail -->
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_r5_tests.rs::r5_an_empty_v0012_log_under_an_anchor_of_count_0_still_passes -->
- **A log set aside can be read, kept or deleted.** A window shows, as plain text, what still verifies
  and counts the rest. On the desktop you keep it, export it after a confirmation, or delete it; on
  the phone you keep it or delete it.
  <!-- test: crates/sovereign-shell/src/clog_hosts_shell_tests.rs::dg3_the_window_shows_what_still_verifies_as_plain_text_and_counts_the_rest -->
  <!-- test: crates/sovereign-shell/src/clog_hosts_shell_tests.rs::dg4_keep_closes_the_window_and_changes_nothing -->
  <!-- test: crates/sovereign-shell/src/clog_hosts_shell_tests.rs::dg4_export_asks_at_the_gate_then_gives_the_files_as_they_are -->
  <!-- test: crates/sovereign-shell/src/clog_hosts_shell_tests.rs::dg4_delete_asks_to_confirm_then_removes_the_quarantine_only -->
  <!-- test: frontend/src/lib/components/QuarantinedLogWindow.svelte.test.ts::offers « Keep it » and « Delete it… », and no Export -->
  <!-- test: crates/sovereign-app/src/clog_hosts_app_v2_tests.rs::the_apps_choices_are_keep_and_delete -->
- **Each persona reaches its own set-aside log only.**
  <!-- test: crates/sovereign-shell/src/clog_hosts_shell_tests.rs::dg6_a_duress_session_reaches_its_own_quarantine_only -->
  <!-- test: crates/sovereign-app/src/clog_hosts_app_tests.rs::dg6_a_duress_session_reaches_its_own_quarantine_only -->
- **On the desktop, « Export for an expert » gives the same file names whichever persona's log it
  holds**, each file byte for byte, and an export where two files would take one name is refused and
  writes nothing.
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_hosts_tests.rs::the_export_names_no_persona_whichever_quarantine_it_holds -->
  <!-- test: crates/sovereign-ai/src/orchestrator_clog_hosts_tests.rs::an_export_where_two_files_would_take_one_name_is_refused_and_writes_nothing -->

## Each persona keeps to its own area

- **Each persona has its own device name.** The duress persona's device and profile names are drawn
  at random at setup, or at its first login on an install set up before v0.0.13, and can be changed
  from inside it. This replaces v0.0.12's « both personas see and change the same name ».
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar2_shell_the_duress_session_has_names_of_its_own -->
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar2_shell_an_install_set_up_before_v0013_draws_the_duress_names_at_its_first_duress_login -->
  <!-- test: crates/sovereign-app/src/c_area_walk_tests.rs::ar2_app_the_duress_session_has_names_of_its_own -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §8 -->
- **A duress session does not sync**: it runs no network node, announces nothing and cannot pair, and
  the primary's paired list is left as it is.
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar4_shell_a_duress_session_runs_no_node_and_the_primary_runs_its_own -->
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar3_shell_a_duress_session_cannot_pair_and_leaves_the_primarys_list -->
  <!-- test: crates/sovereign-app/src/c_area_walk_tests.rs::ar4_app_at_every_switch_the_duress_session_runs_no_node_and_the_primary_its_own -->
- **In the app, a duress session's guardian list reads as a persona's with no guardians**, with no
  error, as its guardian offer already did.
  <!-- test: crates/sovereign-app/src/c_area_walk_tests.rs::ar1_app_duress_walk_drives_every_command_of_a_session -->
- **Neither persona finds what the other created**, and the duress walk writes only in its own area.
  On the desktop, the browser keeps a profile of each persona's own.
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::area_shell_the_duress_session_never_lists_the_primarys_objects -->
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::area_shell_a_primary_session_finds_nothing_the_duress_session_created -->
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar1_shell_duress_walk_writes_only_its_own_area -->
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar7_shell_the_browser_profile_is_in_the_personas_area -->
  <!-- test: crates/sovereign-app/src/c_area_walk_tests.rs::area_app_the_duress_session_never_lists_the_primarys_objects -->

## Documents

- **An HTML export shows a document's raw HTML as text**, title included, and a link whose address is
  not a web, mail or relative address as text. Markdown formatting is still rendered.
  <!-- test: crates/sovereign-skills/src/skills/html_export/html_export_tests.rs::i23_a_block_of_raw_html_is_text -->
  <!-- test: crates/sovereign-skills/src/skills/html_export/html_export_tests.rs::i23_the_title_is_escaped_wherever_it_is_shown -->
  <!-- test: crates/sovereign-skills/src/skills/html_export/html_export_tests.rs::i23_other_link_addresses_are_shown_as_text -->
  <!-- test: crates/sovereign-skills/src/skills/html_export/html_export_tests.rs::i23_markdown_formatting_is_still_rendered -->

## Accessibility

- **On the desktop, a screen reader hears the assistant's confirmation, the injection prompt and the
  unsaved-edits prompt, and presses their buttons**; the keyboard does too (Tab, Shift+Tab, Enter or
  Space, and Escape as before), and each says its keys in one line. Only the window on top is heard.
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq1_the_confirmation_is_a_modal_dialog_named_with_its_gravity_word_and_description -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq1_the_injection_prompt_is_a_modal_dialog_and_its_flagged_preview_is_heard_as_drawn -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq1_the_unsaved_edits_prompt_is_a_modal_dialog_with_its_title_body_and_three_buttons -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq4_the_confirmation_tab_cycles_and_a_line_says_the_keys -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq4_enter_on_approve_approves_the_request_on_screen -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq5_a_screen_reader_answers_the_injection_prompt_through_its_gate -->
  <!-- test: crates/sovereign-shell/src/modals_on_top_tests.rs::sq11b_a_notice_over_the_trash_modal_takes_it_out_of_the_tree_and_it_comes_back_with_its_focus -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §3 -->
- **On the desktop, notices are heard and answered too**: a notice holds the focus, and its
  « Restart sync » is reached by Tab. The trash's toast takes a screen reader's click on « Undo »,
  and Ctrl+Z.
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq6_a_notice_is_an_alert_dialog_named_by_its_title_holding_the_focus -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq6_tab_reaches_restart_sync_and_enter_or_space_presses_it -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq7_the_toast_is_a_status_with_its_undo_button_and_does_not_take_the_focus -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq7_a_screen_readers_click_on_undo_brings_the_document_back -->
  <!-- test: crates/sovereign-shell/src/shell_a11y_tests.rs::sq7_ctrl_z_presses_undo_while_the_toast_is_shown -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §3 -->
- **On the desktop, the whole first setup can be done by keys alone**, and a screen reader presses its
  buttons and choices. A group of choices (the bubble styles, the themes) is one Tab stop, and the
  arrows move inside it.
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_the_whole_setup_by_keys_alone -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_welcome_buttons_are_named_as_drawn -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_setup_buttons_by_screen_reader_go_through_the_same_check -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_bubble_the_styles_are_one_tab_stop_entered_on_the_checked_one -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_theme_the_arrows_move_inside_the_group_and_pick_nothing -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §3 -->
- **On the desktop, the recovery wizard, the pairing offer and the guardian enrolment are heard and
  answered from the keyboard**, and so are the bubble-style picker and the right-click menu on a lane's
  label, which the menu key opens.
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_recovery_wizard_is_a_dialog_with_its_buttons_in_every_phase -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_pairing_offer_is_a_dialog_with_its_buttons -->
  <!-- test: crates/sovereign-shell/src/a11y_b_tests.rs::sq10_guardian_enrolment_is_a_dialog_with_done -->
  <!-- test: crates/sovereign-shell/src/a11y_c_tests.rs::picker_is_in_the_tree_while_shown_and_only_then -->
  <!-- test: crates/sovereign-shell/src/a11y_c_tests.rs::picker_the_arrows_move_between_styles -->
  <!-- test: crates/sovereign-shell/src/a11y_c_tests.rs::menu_shift_f10_and_the_menu_key_open_it_on_the_focused_lane -->
  <!-- test: crates/sovereign-shell/src/a11y_c_tests.rs::menu_enter_space_and_a_screen_reader_click_do_what_a_click_does -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §3 -->
- **On the phone, the unlock screen's password field and the setup's AI-nickname field are named** for
  a screen reader.
  <!-- test: frontend/src/lib/components/AppFieldNames.a11y.svelte.test.ts::is named « Password » by a label, its placeholder kept -->
  <!-- test: frontend/src/lib/components/AppFieldNames.a11y.svelte.test.ts::is named by a label that says what it is, its placeholder kept -->
- **On the phone, the setup's keystroke sample field is named « Password sample »** for a screen
  reader, its placeholder kept.
  <!-- test: frontend/src/lib/components/OnboardingWizard.keystroke-name.svelte.test.ts::is the one field of the step, and keeps its placeholder -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.keystroke-name.svelte.test.ts::is still named after a sample is submitted (the field is drawn again) -->
- **On the desktop, the « Alt+F8 to show » hint is a password field's description**, on the login
  form and on the form that joins an existing account: Narrator reads it on request (Narrator+0), not
  when the field takes the focus.
  <!-- test: crates/sovereign-shell/src/hint_described_tests.rs::l6_the_login_forms_password_is_described_by_the_hint -->
  <!-- test: crates/sovereign-shell/src/hint_described_tests.rs::l6_each_secret_field_of_the_join_form_is_described_by_the_hint -->
- **On the desktop, the text on the orange buttons and on the action's gravity badge reads at 4.5:1
  or more**, in both themes, and so do « Approve » on its gravity colour and the trash's « Empty ».
  <!-- test: crates/sovereign-shell/src/text_on_fill_tests.rs::tc1_text_on_the_accent_reaches_4_5_to_1_in_both_themes_at_every_transparency -->
  <!-- test: crates/sovereign-shell/src/text_on_fill_tests.rs::tc2_the_gravity_word_approve_and_empty_reach_4_5_to_1_in_both_themes -->
  <!-- test: crates/sovereign-shell/src/text_on_fill_tests.rs::tc1_tc2_each_drawing_takes_its_text_from_the_one_function_and_tc4s_keep_theirs -->
- **On the desktop, a text field's border reads at 3:1 or more in both themes, and so does a focused
  field's border.**
  <!-- test: crates/sovereign-shell/src/focused_field_border_tests.rs::tc5_the_text_field_border_reaches_3_to_1_against_every_fill_in_both_themes -->
  <!-- test: crates/sovereign-shell/src/focused_field_border_tests.rs::tc5_the_search_box_draws_the_text_field_border -->
  <!-- test: crates/sovereign-shell/src/focused_field_border_tests.rs::tc3_the_focused_border_reaches_3_to_1_in_both_themes -->
  <!-- test: crates/sovereign-shell/src/focused_field_border_tests.rs::tc3_each_focused_field_draws_its_border_in_the_one_colour -->
- **On the desktop, the outline that marks the chosen row of a list reads at 3:1 or more in both
  themes**: in the question about a name already taken, the trash's « choose a thread », the chooser
  for documents whose thread was deleted, and the Alerts and Previous values windows.
  <!-- test: crates/sovereign-shell/src/chosen_row_outline_tests.rs::tc6_the_chosen_rows_outline_reaches_3_to_1_in_both_themes -->
  <!-- test: crates/sovereign-shell/src/chosen_row_outline_tests.rs::tc6_each_list_strokes_its_chosen_row_in_the_one_colour -->
- **Not reached yet, on the desktop:** the canvas and the shell's own controls. A document cannot be
  opened from the keyboard; the cards, the taskbar, the assistant's bubble, the « + » button, each
  window's close button and each window's own controls (History, Settings, Devices, Models, Alerts,
  the browser, search results…) are read by a screen reader but cannot be pressed by it. The document
  editor takes no action from a screen reader. These need a design of their own, and come next.
  <!-- no-claim -->

## On the phone

- **On the phone, the app writes nothing to the system log**: neither its own code nor its page. The
  system, the web view and the framework the app is built on still log under the app's name; the
  framework writes one line at each start, naming an internal command and none of your data.
  <!-- test: crates/sovereign-app/src/phone_log_tests.rs::the_phones_entry_installs_no_log_subscriber -->
  <!-- test: crates/sovereign-app/src/phone_log_tests.rs::the_phones_entry_sets_a_panic_hook_that_writes_nothing -->
  <!-- test: frontend/src/lib/phoneSilence.test.ts::app.html loads /phone-silence.js as the page's first script, before SvelteKit's, a classic script (no module, async or defer) -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §7 -->

## On the desktop

- **The desktop app releases its database before it exits**, after stopping sync; a task that hangs
  does not hold the exit beyond a bounded wait.
  <!-- test: crates/sovereign-shell/src/c6_shutdown_tests.rs::c6_g1_after_the_close_the_shell_holds_no_handle_on_the_store -->
  <!-- test: crates/sovereign-shell/src/c6_shutdown_tests.rs::c6_g2_p2p_is_stopped_before_the_handle_is_dropped -->
  <!-- test: crates/sovereign-shell/src/c6_shutdown_tests.rs::c6_g3_a_stuck_task_does_not_hold_the_close_past_its_bound -->
  <!-- test: crates/sovereign-shell/src/c6_shutdown_tests.rs::c6_g4_main_closes_the_store_after_the_event_loop -->
- **On Linux under X11 without `libxkbcommon-x11`, the desktop app says what is missing and stops**,
  instead of crashing.
  <!-- test: crates/sovereign-shell/src/display_check.rs::x11_without_its_keyboard_library_is_refused_with_the_sentence -->
  <!-- test: crates/sovereign-shell/src/display_check.rs::the_x11_sentence_names_the_library_the_packages_and_wayland -->
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §4 -->
- **The release files no longer carry the paths of the computer that built them.**
  <!-- manual: doc/plans/RELEASE-v0.0.13-checklist.md §5 -->

## Known issues

- **On Windows, the first opening of a new account's database can rarely fail** with « … could not be
  opened: … Access is denied ». Trying again works.
  <!-- no-claim -->

## Known limitations

- **Mixed versions:** a device still on v0.0.12 may announce conflicts that did not happen (« edited on
  both devices »), and never says that it is the one to update. Updating it ends them; nothing was
  exchanged, and History holds nothing new.
- **A merge made on a v0.0.12 device** still deletes the source thread, and on your v0.0.13 devices its
  documents arrive without a thread. Update every device before merging.
- **The media copy:** no screen lists what could not be copied, so you learn how many, not which, and
  no document shows its images yet. A file above 4 GiB is not copied.
- **Accessibility:** on the desktop, the canvas and each window's own controls are not reached by a
  screen reader or the keyboard yet (see Accessibility above). On the phone, provenance is shown by
  colour only.
- **In a conversation with the assistant** (rather than a direct request), a write is proposed by the
  names the model used and looked up again after you approve.
- **Undo through the assistant** is for a merge only; a rename or a move is undone by hand. The
  assistant does not export or import files.
- **Two desktops editing the same document at the same time**: the last save wins, and the other text
  is kept in the document's History. Merging both is planned for a later release.
- **The assistant reads requests in English.** When several documents share a title, it does not pick
  one: act from the document itself on the canvas.
- **The personal-data search** finds values by their patterns only.
- **A computer clock set wrong can empty the trash early**: the 30 days are counted on this device's
  clock.
- **The desktop has no lock and no log out yet**; the session stays open until you quit.
- **The device name, the clipboard clearing and the trash's "already in the trash" message** are
  desktop-only for now.
- **Contrast:** on the desktop, the hints (the dimmest text) and the text on the canvas's coloured
  lanes, the taskbar's launcher letters, the avatars and the bubble styles do not all reach 4.5:1
  yet, and in the light theme the taskbar's mark of an open window does not reach 3:1. Their colours
  wait for the palette's design.
- **On the phone, a screen reader announces three close buttons by their sign** (« × » in Inbox and in
  a contact's details, « ✕ » in Settings), and « New document » and « New lane » open the system's own
  prompt, whose field has no name.
- **On the desktop's login screen, « Forgot your password? Recover with guardians » is announced as a
  button, but only the mouse opens it**: a screen reader's press and the keyboard do not. The recovery
  wizard it opens answers the keyboard.
- **On the desktop, Shift+F10 does not open a lane's menu yet;** the menu key does.
- **On the desktop, a screen reader does not announce the trash's toast when it appears;** Ctrl+Z still
  undoes the deletion while it is shown.
- **A slow phone can stay on « Loading... »** when it starts: the screen asks three times, 7 seconds
  apart, whether the app is ready, then stops asking.
- **The phone cannot look up names**: it syncs on the local network and with devices given by IP
  address, not through servers given by name.
- **Markdown marks stay visible** (`#`, `**`, `[…](…)`), dimmed beside the formatting they produce,
  and there is no formatting toolbar yet.
- **Restoring from a crowd backup** does not yet recognise the passphrase of accounts created since
  v0.0.8. Guardian access recovery is not affected.
- **The embedded browser's protections are being reworked**; treat it as an ordinary browser.
- **Bulk import and the guardian app are not part of the download assets**: build them from source
  (see `doc/RELEASE.md`).
- **Email stays dormant**: it is turned off in v0.0.13, and its mail library is updated with it in
  v0.0.14, when email comes, read-only. **No GPU acceleration** in the desktop app.
- **An old plain-text document whose whole text is a JSON object with a `body` field** is read as
  that field alone, on both desktop and phone.
- **When a phone joins an existing account**, its password fields have no "show" button yet. They
  stay hidden while you type.

## Downloads

| File | What it is |
|---|---|
| `sovereign.exe` | Desktop app for Windows (native shell, CPU-only) |
| `sovereign-linux-x86_64` | Desktop app for Linux (native shell) |
| `sovereign-v0.0.13.apk` | Android app (debug-signed) |
| `SHA256SUMS` | Checksums for the files above |

**Linux under X11 needs `libxkbcommon-x11`** (`libxkbcommon-x11-0` on Debian and Ubuntu); without
it the desktop app says so and stops. Under Wayland it is not needed.

How each file is built, and the checks run before publishing: `doc/RELEASE.md`.

---

*Sovereign GE is developed by Céline Lenoble with Claude (Anthropic).*
