# Sovereign GE v0.0.14 — email to read, and a more accessible desktop

*Your data, your rules.* v0.0.14 brings email to the desktop, read-only: each device fetches its own mail,
nothing is written to your mail server, and nothing is sent. The desktop gives a screen reader what appears,
reaches more by the keyboard and takes a new palette; the assistant's questions wait for your answer; and on the
phone, a link asks before it opens.
<!-- no-claim -->

## Email, read-only, on the desktop

- **Mail can now be read in Sovereign, on the desktop.** Reading is switched on in this release, decided by the
  project owner (2026-12-03). Sending is not part of v0.0.14: composing and sending are left out of the build,
  and no mail is ever sent.
  <!-- test: crates/sovereign-shell/src/c_comms_l4a_tests.rs::host_with_the_switch_on_constructs_the_engine_and_gives_the_assistant_its_mail_source -->
  <!-- test: crates/sovereign-shell/src/c_comms_l4a_tests.rs::cm23_the_shells_mail_switch_is_the_releases_constant -->
  <!-- test: crates/sovereign-shell/src/c_area_walk_tests.rs::ar1_shell_the_duress_walks_mail_lands_in_its_own_area -->
  <!-- test: crates/sovereign-shell/tests/c_comms_l4a_scans.rs::cm23_compose_and_send_are_compiled_off_in_the_shell -->
  <!-- test: crates/sovereign-shell/tests/c_comms_l4a_scans.rs::cm23_the_sending_library_is_not_linked_or_is_0_11_24_or_later -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg1_lg2_lg3_requests.rs::lg3_a_sending_purpose_is_refused_and_nothing_leaves -->
- **Nothing is written to your mail server.** Sovereign reads which messages are read and where each one is,
  and never changes either: reading a message here does not mark it read on the server, and deleting one hides it
  on this device only, where you can bring it back.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm1_read_only.rs::cm1_every_path_of_the_engine_sends_only_the_listed_commands -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm1_read_only.rs::cm1_no_flag_changes_on_the_server -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm2_place.rs::cm2_read_state_is_the_servers_seen_flag_at_the_first_fetch -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm3_her_hide.rs::cm3_her_hide_holds_through_syncs_and_a_reopening_and_changes_nothing_on_the_server -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm2_place.rs::cm2_a_hidden_message_is_undoable -->
- **Each device fetches its own mail**; messages do not travel between your devices. The first fetch of a folder
  goes back one month, and every folder is fetched but spam and trash. Mail is fetched when you press « Fetch
  mail », and once at each unlock; never on a timer.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm6_cursors.rs::cm6_the_first_sync_fetches_the_month_and_not_a_message_older_than_a_month -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm6_cursors.rs::cm6_a_later_sync_fetches_only_the_uids_above_the_cursor -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm2_place.rs::cm2_a_message_no_longer_in_any_fetched_folder_is_hidden_its_original_kept -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm9_keys_once.rs::cm9_a_fetch_writes_no_message_contact_or_conversation_row_to_the_graph_store -->
  <!-- test: crates/sovereign-shell/src/c_comms_l4d_tests.rs::cm27_each_unlock_fetches_every_account_whose_password_is_kept_once -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **Two accounts, each with an app password.** The account form asks your address and the password, and you
  choose where the password is kept: on this device only, or for the account on all your devices, encrypted. It
  is never written to a configuration file or a log. Deleting an account on one device removes a password kept
  for all your devices from every device.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm20_accounts.rs::cm20_two_accounts_from_the_configuration_each_sync_with_its_own_credential_cursors_and_folders -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm21_password.rs::cm21_a_password_kept_for_this_device_stays_on_it -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm21_password.rs::cm21_a_password_kept_account_wide_travels_encrypted_in_the_vault -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm21_password.rs::cm21_the_password_is_never_in_a_configuration_file_nor_in_a_log -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm22_deletion.rs::cm22_deleting_an_account_removes_its_account_wide_password_on_every_device -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **Your password goes only to the server it is for.** Sovereign checks the server's certificate as usual and,
  for Gmail and Fastmail, also against the authorities they use: when a server presents another authority,
  Sovereign asks you, and nothing is fetched unless you trust it. For another provider, the authority is trusted
  at the first connection and named in the account form. Connections are encrypted from the first byte, and only
  public addresses are reached.
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_a_chain_ending_in_the_pinned_set_passes_and_the_credential_goes_after -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_the_shipped_sets_equal_the_table_root_by_root_by_fingerprint -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_normal_validation_comes_first_even_when_the_pin_would_pass -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_a_chain_ending_outside_the_pinned_set_is_blocked_and_the_question_names_server_presented_and_expected -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_refusing_the_new_authority_leaves_nothing_fetched -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_a_provider_not_in_the_list_is_pinned_at_its_first_connection_after_normal_validation -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg4_tls_and_pins.rs::lg4_tls_from_the_first_byte -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg5_addresses_and_waits.rs::lg5_private_and_link_local_addresses_are_refused_even_with_the_test_allowance -->
- **A message is from a contact only when your provider verified its sender.** Sovereign reads the result Gmail
  or Fastmail recorded when it received the message: a DMARC pass for the sender's domain, or for a parent domain
  of it. Any other mail goes to « Not recognized », marked as not verified, with its address shown, and is never
  mixed with a contact's. For an account at another provider, all mail is in « Not recognized », as its form
  says.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_verified.rs::cm24_each_verdict -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_verified.rs::cm24_a_dkim_pass_without_a_dmarc_pass_is_not_verified -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_one_line_provider.rs::cm24_a_sender_s_line_right_under_gmail_s_is_not_read_whatever_it_says -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_parent_domain.rs::cm24_a_pass_declared_for_a_parent_of_the_from_domain_verifies -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_parent_domain.rs::cm24_a_pass_for_a_sibling_does_not_verify -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_verified.rs::cm24_a_sender_not_verified_is_never_mixed_with_a_contact_and_makes_no_stub -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm24_verified.rs::cm24_an_account_whose_provider_identifier_is_not_known_verifies_no_sender -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **The inbox lists your contacts by what you did with them** over the last 30 days, the messages you sent them
  and the documents you made from their mail, with your favourites first. Opening a message counts for nothing.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm18_inbox_order.rs::cm18_the_count_is_of_messages_she_sent_and_documents_she_linked_within_the_window -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm18_inbox_order.rs::cm18_the_window_slides_and_says_where_it_starts -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm18_inbox_order.rs::cm18_opening_a_message_counts_for_nothing -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm18_inbox_order.rs::cm18_favourites_come_first_however_rare_ordered_among_themselves_by_their_acts -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **Conversations follow replies, never subjects.** A reply joins the conversation of the message it answers, and
  nothing you decide for one message or contact passes to another through a conversation.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm16_threads.rs::cm16_a_reply_and_a_reply_to_it_join_the_conversation_of_the_message_they_answer -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm16_threads.rs::cm16_conversations_are_never_threaded_by_subject -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm16_threads.rs::cm16_a_sender_not_verified_is_threaded_only_with_others_not_verified -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm16_nothing_inherited.rs::cm16_a_rule_for_a_contact_is_not_inherited_by_another_contacts_reply_in_its_conversation -->
- **A message is shown as text.** Nothing remote is loaded, by a fetch or by opening a message. A link shows the
  address it opens, and opens only when you choose it, in Sovereign's browser. A message that names no character
  set is read as UTF-8 when it is valid UTF-8, and as Windows-1252 otherwise, so older mail keeps its accents.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_text.rs::cm8_no_remote_content_is_loaded_by_a_sync_or_by_the_walk -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_text.rs::cm8_fastmail_like_structure_html_only_is_turned_into_plain_text -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_text.rs::cm8_the_first_text_plain_part_is_shown_before_any_html -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_no_charset.rs::cm8_an_unlabelled_part_in_latin1_shows_its_accents -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_no_charset.rs::cm8_an_unlabelled_part_in_valid_utf8_is_read_as_utf8 -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **Mail that cannot be read is said, never shown empty.** A part Sovereign cannot read says « A part of this
  message cannot be read. »; a message it cannot read within its limits is kept, its line ending « could not be
  read safely »; a message over 32 MiB is not fetched, and is listed under « Messages too large » with its size and
  date. A fetch that fails says so.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_text.rs::cm8_a_part_that_cannot_be_decoded_is_said_as_such_never_empty -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_text.rs::cm8_a_part_in_an_unknown_charset_is_never_shown_as_empty -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_hostile.rs::cm8_a_fetch_goes_on_past_messages_built_to_break_the_readings -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm8_text.rs::cm8_a_message_past_the_size_bound_is_not_fetched_whole_nor_stored_and_one_line_says_it -->
  <!-- test: crates/sovereign-shell/src/c_comms_cm8_hostile_tests.rs::cm8_messages_built_to_break_the_readings_are_fetched_listed_and_opened -->
  <!-- test: crates/sovereign-shell/src/c_comms_cm8_hostile_tests.rs::cm8_a_fetch_that_fails_inside_the_engine_is_said -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **Personal data in your mail is handled as in your documents.** Each value found in a message is shown by its
  label, the message as received is kept unchanged and encrypted, and the review window lists the values found in
  messages beside those found in documents.
  <!-- test: crates/sovereign-ai/src/pii/c_comms_mail_tests.rs::cm10_the_ingest_replaces_each_value_found_by_a_token_whose_record_holds_it_encrypted -->
  <!-- test: crates/sovereign-ai/src/pii/c_comms_mail_tests.rs::cm10_the_inbox_shows_each_token_by_its_label_never_the_raw_token -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm10_original_and_body.rs::cm10_the_original_stays_as_served_whatever_the_ingest_did -->
  <!-- test: crates/sovereign-ai/src/pii/c_sweep_messages_tests.rs::sw5_a_value_found_in_a_message_is_a_row_of_the_window -->
  <!-- test: crates/sovereign-shell/src/c_sweep_messages_shell_tests.rs::sw5_a_message_row_reads_as_a_document_row -->
- **The assistant reads your mail only when you ask about mail**, through its two mail tools, with personal data
  masked and the mail marked as outside content. It finds only what the inbox shows, and its saved record of a
  turn keeps none of a message's text.
  <!-- test: crates/sovereign-ai/src/orchestrator_c_comms_tests.rs::cm11_a_turn_not_about_mail_reads_no_mail_and_gives_the_model_none -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_comms_tests.rs::cm11_search_messages_gives_the_model_the_tokenised_body_by_its_labels_fenced -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_comms_tests.rs::cm11_list_contacts_reads_the_mail_contacts_masked_by_their_label_and_fenced -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm11_mail_for_model.rs::cm11_a_message_hidden_on_the_device_is_not_found_until_it_is_shown_again -->
  <!-- test: crates/sovereign-shell/tests/c_comms_l4a_scans.rs::cm11_shell_no_place_that_reads_mail_hands_anything_to_a_model -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_comms_tests.rs::cm12_the_trace_keeps_a_search_messages_round_as_its_tool_arguments_outcome_and_a_line_never_the_mail -->
- **Asked for your contacts or your messages, the assistant lists them in the Chat, newest first**, by the date
  your server received each message, not the date its sender wrote.
  <!-- test: crates/sovereign-ai/src/orchestrator_c_comms_l4b_tests.rs::cm25_the_messages_report_lists_them_in_the_order_the_mail_source_gives_newest_first -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm25_order.rs::cm25_a_message_whose_date_header_is_later_than_every_others_but_received_first_is_listed_last -->
  <!-- test: crates/sovereign-shell/src/c_comms_l4a_tests.rs::cm25_no_line_of_the_chat_is_a_fence_line -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **What you do in the inbox is yours.** On a message: hide it on this device, make a document from its text or
  from an attachment in the thread you choose, or file it into a thread. On a contact: make it a favourite, choose
  its nature, or file its mail into a thread. Nothing is filed without your choice, a filing can be undone, and what
  you add travels to your other devices, matched to each message there.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm17_filing.rs::cm17_nothing_is_filed_without_her_choice_not_even_by_a_threads_name -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm17_filing.rs::cm17_a_rule_for_a_contact_files_its_messages_held_and_its_later_ones_and_no_others -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm17_filing.rs::cm17_she_can_undo_a_rule_and_what_she_filed_alone_stays -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm17_filing.rs::cm17_she_can_undo_a_one_message_filing -->
  <!-- test: crates/sovereign-p2p/tests/c_comms_cm15_additions_travel.rs::cm15_her_mail_additions_travel_by_device_sync_keyed_by_identity_and_so_does_their_undoing -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm15_additions.rs::cm15_her_additions_on_one_device_are_found_on_the_other_by_the_identities_it_computed_itself -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **The mail screens are made for the keyboard and a screen reader from the start**: the account form, the
  inbox, a contact's messages, a message and their dialogs are in the accessibility tree and answer the keyboard.
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §1 -->
- **What Sovereign asks of your mail server is logged, without content**: each request made in your open session, let
  through or refused, is written to your session log with its server and its outcome, never with a message or a password.
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg7_log.rs::lg7_each_request_let_through_and_refused_is_written_with_persona_purpose_server_and_outcome -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg7_log.rs::lg7_the_log_holds_neither_content_nor_credential -->
  <!-- test: crates/sovereign-shell/src/l4c_mends_shell_tests.rs::lg7_the_gates_account_is_in_the_open_personas_session_log_never_another_nor_tracing -->

## The assistant's questions wait for you

- **The assistant's questions wait for your answer.** The confirmation of an action and the choice on a suspected
  injection no longer close after 120 seconds: they wait while your session is open, and are withdrawn when it
  ends. A question nobody answered is never counted as a « no ».
  <!-- test: crates/sovereign-ai/src/orchestrator_c_wait_tests.rs::a_confirmation_left_unanswered_for_an_hour_still_waits_and_an_answer_then_is_applied -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_wait_tests.rs::an_injection_choice_left_unanswered_for_an_hour_still_waits_and_an_answer_then_is_applied -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_wait_tests.rs::a_sessions_end_withdraws_the_confirmation_and_leaves_the_trust_state_byte_for_byte -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_wait_tests.rs::what_nobody_answered_in_a_chat_turn_is_said_as_no_answer_never_as_her_decline -->
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::no_prompt_closes_by_itself_at_any_time -->
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::no_prompt_carries_or_draws_a_countdown -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §3 -->
- **While the choice on a suspected injection waits, the flagged content reaches no model**; and while a question
  waits, the rest of Sovereign goes on: a save and a sync complete.
  <!-- test: crates/sovereign-ai/src/orchestrator_c_wait_tests.rs::while_the_injection_choice_waits_an_hour_the_flagged_output_reaches_no_model_and_the_turn_holds -->
  <!-- test: crates/sovereign-ai/src/orchestrator_c_wait_tests.rs::while_a_question_waits_an_hour_a_save_and_a_sync_from_a_peer_complete -->
- **On the desktop, after a pause the question is asked again before an answer counts**: when the window lost the
  focus or was hidden, or after five minutes without a key, a click, the wheel or a screen reader's action. It
  then says « Asked again after a pause. »
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::after_the_window_lost_the_focus_the_confirmation_is_given_again_before_an_answer_counts -->
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::after_five_minutes_without_input_the_confirmation_is_given_again_before_an_answer_counts -->
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::after_five_minutes_without_input_the_injection_prompt_is_given_again_before_an_answer_counts -->
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::after_an_absence_a_pointer_that_only_moves_gives_nothing_again_and_answers_nothing -->
  <!-- test: crates/sovereign-shell/src/c_wait_tests.rs::the_asked_again_line_says_asked_again_after_a_pause -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §3 -->

## Accessibility on the desktop

- **What appears without taking the focus is given to a screen reader, once**: the trash's toast, the
  assistant's replies in the Chat (« Assistant » before the text) and « Assistant is thinking », the errors of the
  login, join and setup forms, the password's strength when its word changes, Search's number of results once you
  pause typing, and the status line's notice. Your own messages are not announced.
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_the_trash_toast_is_announced_once_polite_and_takes_no_focus -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_a_new_reply_is_announced_once_with_assistant_before_its_text -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_assistant_is_thinking_is_announced_when_a_reply_is_awaited -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_invalid_password_on_the_login_form_is_announced_assertive -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_the_strength_is_announced_when_its_word_changes_not_at_every_key -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_searchs_number_is_announced_once_typing_has_paused -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_the_status_lines_notice_is_announced_when_it_appears_or_changes -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_the_persons_own_message_is_not_announced -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy2_only_what_appears_is_announced -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
- **On the setup's password step, « Next » says what the password still needs** when it cannot go on, in an error
  line drawn on screen and given to a screen reader.
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_next_on_a_weak_password_sets_and_says_what_it_needs -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy1_next_says_passwords_dont_match_and_what_the_password_lacks_comes_first -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
- **Shift+F10 on a lane's label that has the keyboard's focus opens its menu**, as the menu key does, and a
  modifier key pressed alone changes nothing.
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy6_shift_then_f10_on_a_lanes_label_opens_its_menu -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy6_a_modifier_alone_moves_no_focus -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy6_a_modifier_alone_types_nothing_and_closes_nothing -->
- **« Forgot your password? Recover with guardians » on the login screen is reached by Tab**, and opened by Enter,
  Space or a screen reader's press.
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy7_tab_reaches_the_recovery_link_after_the_fields -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy7_enter_or_space_on_the_link_opens_the_recovery_wizard -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy7_a_screen_readers_click_opens_it_and_its_focus_lands_on_it -->
- **The password fields of the login and join forms say their key in their name**: the login form's « Password, Alt+F8 to show », and the join form's fields
  by their own labels followed by « , Alt+F8 to show ».
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy8_each_secret_field_of_the_login_and_join_forms_says_its_key_in_its_name -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
- **A checkbox says its state, and a notice says its title once**, holding the focus from its first frame.
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy3_the_checkbox_says_its_state_and_toggles -->
  <!-- test: crates/sovereign-shell/src/csay_tests.rs::sy5_a_notice_says_its_title_once_and_holds_the_focus_from_its_first_frame -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
- **A screen reader's highlight can follow what is drawn**: each element of the screens it reads carries the
  rectangle where it is drawn.
  <!-- test: crates/sovereign-shell/src/sy4_tests.rs::sy4_the_login_form_carries_its_bounds -->
  <!-- test: crates/sovereign-shell/src/sy4_tests.rs::sy4_the_action_confirmation_carries_its_bounds -->
  <!-- test: crates/sovereign-shell/src/sy4_tests.rs::sy4_a_notice_carries_its_bounds -->
  <!-- test: crates/sovereign-shell/src/sy4_tests.rs::sy4_the_chat_window_carries_its_bounds -->
  <!-- test: crates/sovereign-shell/src/sy4_tests.rs::sy4_a_screen_keeps_its_bounds_after_many_other_texts_are_shaped -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
- **At 200 %, the setup, the login form and the join form can be completed** in a view 400 pixels high: the view
  follows the focused field and the wheel, and a screen reader's move to a field brings it into view. An open window
  is brought back above the taskbar when the zoom or the window's size changes.
  <!-- test: crates/sovereign-shell/src/sy10_tests.rs::sy10_the_join_form_can_be_completed_at_200_percent -->
  <!-- test: crates/sovereign-shell/src/sy10_tests.rs::sy10_the_login_form_can_be_completed_at_200_percent -->
  <!-- test: crates/sovereign-shell/src/sy10_tests.rs::sy10_each_step_of_the_setup_can_be_completed_at_200_percent -->
  <!-- test: crates/sovereign-shell/src/sy10_tests.rs::sy10_a_screen_readers_focus_brings_a_field_of_a_locked_form_into_the_view -->
  <!-- test: crates/sovereign-shell/src/sy10_tests.rs::sy10_a_window_open_before_ctrl_plus_is_inside_the_view_after_it -->
  <!-- test: crates/sovereign-shell/src/sy10_tests.rs::sy10_a_window_is_inside_the_view_after_the_shells_window_is_made_smaller -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §2 -->
- **The Alerts window answers the keyboard and a screen reader**: its alerts and the documents whose thread was
  deleted are in the accessibility tree as drawn; a screen reader's press on a button acts on its own row, also
  when the list changed since; the selected row holds the focus; and the row the keys act on is always drawn whole.
  <!-- test: crates/sovereign-shell/src/c_alrt_tests.rs::alerts_window_is_in_the_tree_as_drawn_top_to_bottom -->
  <!-- test: crates/sovereign-shell/src/c_alrt_tests.rs::alerts_a_screen_reader_click_on_an_alert_button_acts_on_its_own_row -->
  <!-- test: crates/sovereign-shell/src/c_alrt_tests.rs::alerts_a_screen_reader_click_on_a_deleted_thread_button_acts_on_its_own_document_or_group -->
  <!-- test: crates/sovereign-shell/src/c_alrt_tests.rs::alerts_the_tree_focus_is_on_the_selected_row_and_follows_up_and_down -->
  <!-- test: crates/sovereign-shell/src/c_alrt_tests.rs::alerts_down_to_the_last_alert_leaves_it_drawn_whole_inside_the_list -->
  <!-- test: crates/sovereign-shell/src/rc1_mends_alerts_tests.rs::alerts_a_dismiss_from_a_tree_given_before_a_refresh_dismisses_the_alert_it_stood_for -->
  <!-- test: crates/sovereign-shell/src/rc1_mends_alerts_tests.rs::alerts_a_button_whose_alert_is_gone_does_nothing -->
  <!-- test: crates/sovereign-shell/src/alerts_follow_drawn_tests.rs::alerts_a_click_on_a_drawn_dismiss_dismisses_the_alert_drawn_there_and_no_other -->
- **Not reached yet, on the desktop:** the canvas's cards cannot be focused or opened from the keyboard; a card's
  menu, the taskbar and most windows' own controls (History, Settings, Devices, Models, the browser, search
  results…) are read by a screen reader but cannot be pressed by it; the document editor takes no action from a
  screen reader. These need a design of their own.
  <!-- no-claim -->

## What the desktop shows

- **A new palette, in both themes**: twelve lane colours that each carry a readable label, stronger lane bands in
  the dark theme, every level of text, hints included, at 4.5:1 or more, and one brand orange that is never used
  for text. A mark that shows a state reads at 3:1 or more.
  <!-- test: crates/sovereign-shell/src/cpal_tests.rs::pl1_the_entries_take_their_values -->
  <!-- test: crates/sovereign-shell/src/cpal_tests.rs::pl2_each_text_level_reaches_its_floor_on_every_fill -->
  <!-- test: crates/sovereign-shell/src/cpal_tests.rs::pl3_text_on_each_hue_is_white_and_reaches_4_5 -->
  <!-- test: crates/sovereign-shell/src/cpal_tests.rs::pl4_dark_bands_are_the_hue_at_0_34_over_the_alternating_lanes -->
  <!-- test: crates/sovereign-shell/src/cpal_tests.rs::pl6_no_text_is_drawn_in_the_accent -->
  <!-- test: crates/sovereign-shell/src/cpal_tests.rs::pl7_the_state_mark_reaches_3_to_1_on_every_fill -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §3 -->
- **Text in a colour of meaning reads at 4.5:1 in both themes**: errors, warnings, success and a destructive menu
  row each have a value per theme. The inbox's unread count is now on the orange.
  <!-- test: crates/sovereign-shell/src/cpal_pl11_tests.rs::pl11_each_colour_of_meaning_takes_its_value_in_each_theme -->
  <!-- test: crates/sovereign-shell/src/cpal_pl11_tests.rs::pl11_each_text_in_a_colour_of_meaning_reads_at_4_5_on_its_fill -->
  <!-- test: crates/sovereign-shell/src/cpal_pl11_tests.rs::pl11_the_unread_count_is_on_the_brand_orange_in_tc1s_text -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §3 -->
- **A fresh install starts in the default configuration's theme**, dark.
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh2_a_fresh_install_starts_in_the_theme_of_the_default_configuration -->
- **The window's title is « Sovereign GE »**, and the Chat opens without a developer's text.
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh3_the_windows_title_is_sovereign_ge_without_counters -->
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh4_the_chat_opens_empty_without_a_developers_text -->
- **Sovereign's own texts use words where a sign could not be drawn**: « Reload » in the browser's bar, and an
  action's outcome in the Chat is said in words, such as « Done: » or « Failed: ».
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh5_no_sign_a_default_font_lacks_in_the_shells_own_texts -->
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh5_the_outcome_lines_the_chat_draws_are_words_with_glyphs -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §3 -->
- **The password's strength word no longer covers a label**, the status bar never cuts an item, and a notice's hint
  names Escape.
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh1_the_strength_word_covers_no_other_text_at_two_ui_scales -->
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh6_the_status_bar_never_cuts_an_item -->
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh7_a_notices_drawn_hint_names_escape -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §3 -->
- **Enter in Search asks the assistant to search** for what you typed, in the Chat.
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh8_enter_in_search_asks_the_assistant_to_search -->
- **The guardian enrolment window no longer gives a screen reader a label it does not draw.**
  <!-- test: crates/sovereign-shell/src/cshow_tests.rs::sh9_the_guardian_enrolment_says_what_it_draws_no_more -->
- **Every window draws inside its own frame**, so with a window open, the taskbar and the status line are drawn
  whole.
  <!-- test: crates/sovereign-shell/src/frame_balance_tests.rs::every_window_kind_closes_what_its_drawing_opens -->
  <!-- test: crates/sovereign-shell/src/frame_balance_tests.rs::every_modal_closes_what_its_drawing_opens -->
  <!-- test: crates/sovereign-shell/src/frame_balance_tests.rs::with_the_mail_inbox_open_the_taskbar_and_the_status_line_are_drawn_outside_it_and_whole -->
- **A word wider than its line is broken**, in every window, the Chat and the inbox included.
  <!-- test: crates/sovereign-shell/src/check2_shell_tests.rs::ch12_the_shaper_breaks_a_word_wider_than_its_line_and_keeps_every_line_within_it -->
  <!-- test: crates/sovereign-shell/src/check2_shell_tests.rs::ch12_a_word_wider_than_the_chat_is_broken_within_its_right_edge -->
  <!-- test: crates/sovereign-shell/src/check2_shell_tests.rs::ch12_a_word_wider_than_the_inbox_is_broken_within_its_right_edge -->

## The on-device assistant

- **Asking the assistant to « open » a document opens it on the desktop**, as a click on its card does. A document
  no longer on the canvas opens no window and says so, and a restore or a find-and-replace asked by a sentence
  opens no window. Until v0.0.14 the assistant replied that it had opened the document, and nothing opened.
  <!-- test: crates/sovereign-shell/src/c_host_open_tests.rs::open_by_the_assistant_opens_the_document_on_top_with_the_chat_under_it -->
  <!-- test: crates/sovereign-shell/src/c_host_open_tests.rs::the_window_after_the_assistants_open_is_the_window_after_a_click_on_its_card -->
  <!-- test: crates/sovereign-shell/src/c_host_open_tests.rs::a_document_put_in_the_trash_since_it_was_named_opens_no_window_and_says_so -->
  <!-- test: crates/sovereign-shell/src/c_host_open_tests.rs::restore_and_find_replace_by_a_sentence_open_no_window_and_bring_none_to_the_front -->
- **If the assistant's conversation log is put back to an earlier state during a session**, from the assistant's
  next reading of it, it reads nothing more from it and writes nothing more to it for that session, and says so once; the next login checks
  the log as before.
  <!-- test: crates/sovereign-ai/src/orchestrator_lg7_tests.rs::lg7_a_log_put_back_during_the_session_is_said_once_and_gives_no_history -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lg7_tests.rs::lg7_no_line_is_written_to_the_log_after_it_is_found_altered -->
  <!-- test: crates/sovereign-ai/src/orchestrator_lg7_tests.rs::lg7_the_login_after_it_quarantines_as_today -->
  <!-- test: crates/sovereign-ai/src/lg7_history_read_tests.rs::lg7_a_log_put_back_to_an_earlier_copy_during_the_session_gives_no_history -->

## On the phone

- **A link in a document no longer takes the app's own page away.** Tapping a web link asks « Open this address in
  your browser? », with the address's host on its own line and then the whole address; only « Open » hands it to
  your browser. A link to anything else is shown as its text, and a mail address is text.
  <!-- test: crates/sovereign-app/src/cpage_guard_tests.rs::pg1_a_web_address_is_refused_whatever_its_form -->
  <!-- test: crates/sovereign-app/src/cpage_guard_tests.rs::pg1_other_schemes_are_refused -->
  <!-- test: frontend/src/lib/components/cpage.hosts.svelte.test.ts::a tapped web link is not followed, and asks -->
  <!-- test: frontend/src/lib/components/cpage.hosts.svelte.test.ts::« Open » hands that address to the browser, once, and closes the question -->
  <!-- test: frontend/src/lib/components/cpage.hosts.svelte.test.ts::a mail address is shown as text, not as a link -->
  <!-- test: frontend/src/lib/components/OutsideLinkQuestion.svelte.test.ts::the host first, on a line of its own, then the address whole -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §4 -->
- **That question answers a screen reader and the keys**: it is an alert dialog named by its question, with
  « Open » and « Cancel » only; the focus starts on « Cancel », and Escape cancels.
  <!-- test: frontend/src/lib/components/OutsideLinkQuestion.svelte.test.ts::is a modal alert dialog named by the question, address included -->
  <!-- test: frontend/src/lib/components/OutsideLinkQuestion.svelte.test.ts::has two buttons, « Open » and « Cancel », and no other -->
  <!-- test: frontend/src/lib/components/OutsideLinkQuestion.svelte.test.ts::the focus is on « Cancel » when the question opens -->
  <!-- test: frontend/src/lib/components/OutsideLinkQuestion.svelte.test.ts::Escape is « Cancel » -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §4 -->
- **The phone's page names no address on the device itself, and its forms go only to the app's own page.**
  <!-- test: crates/sovereign-app/src/cpage_policy_tests.rs::pg5_the_phone_names_no_address_on_the_device -->
  <!-- test: crates/sovereign-app/src/cpage_policy_tests.rs::pg5_both_restrict_forms_to_the_apps_own_page -->
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §4 -->
- **Close buttons are named « Close »** for a screen reader, in Inbox, a contact's details, Settings and the model
  panel. The number of suggestions is text, no longer a button that opened nothing.
  <!-- test: frontend/src/lib/components/ctalk.close.svelte.test.ts::the Inbox's close button is named « Close », and closes it -->
  <!-- test: frontend/src/lib/components/ctalk.close.svelte.test.ts::a contact's details' close button is named « Close », and closes them -->
  <!-- test: frontend/src/lib/components/ctalk.close.svelte.test.ts::Settings' close button is named « Close », and closes it -->
  <!-- test: frontend/src/lib/components/ctalk.close.svelte.test.ts::the model panel's close button is named « Close », and closes it -->
  <!-- test: frontend/src/lib/components/ctalk.close.svelte.test.ts::the number of suggestions is in the sheet as text a screen reader reads -->
- **« New document » and « New lane » ask in the app's own dialog**, not the system's prompt: Enter creates, Escape
  or Back cancels, and an empty name creates nothing and says why.
  <!-- test: frontend/src/lib/components/mobile/Fab.ctalk.svelte.test.ts::Enter creates with the typed text, closes the dialog, and the focus returns to the « + » -->
  <!-- test: frontend/src/lib/components/mobile/Fab.ctalk.svelte.test.ts::Escape cancels: nothing is created, and the focus returns to the « + » -->
  <!-- test: frontend/src/lib/components/mobile/Fab.ctalk.svelte.test.ts::the phone's Back cancels: nothing is created, and the focus returns to the « + » -->
  <!-- test: frontend/src/lib/components/mobile/Fab.ctalk.svelte.test.ts::an empty name creates nothing, and the dialog says why, as text a screen reader reads -->
- **On a first device, each step of the setup after the welcome gives « Step N of 8 » and its title** to a
  screen reader as it appears, and on the last
  step the focus moves onto « Get Started ».
  <!-- test: frontend/src/lib/components/OnboardingWizard.ctalk.svelte.test.ts::each move forward, Welcome to Keystroke enrollment: a live region holds « Step N of 8 » and the title, and the page’s title changes -->
  <!-- test: frontend/src/lib/components/OnboardingWizard.ctalk.svelte.test.ts::the page moves the focus onto « Get Started », even when « Next » had it (a focus that stays on the button whose words change is not said) -->
- **In a merged lane, a document edited after the merge is drawn no later than the lane's end date**, as on the
  desktop, and both show a lane's documents in the same order.
  <!-- test: frontend/src/lib/components/mobile/MobileCanvas.g32.svelte.test.ts::an ended lane's card edited after the merge is drawn at the end date -->
  <!-- test: frontend/src/lib/components/mobile/MobileCanvas.g32.svelte.test.ts::a lane's cards come in the service's order, whatever their modified_at says -->
  <!-- test: crates/sovereign-functions-test/tests/lane_in_time.rs::g32_in_an_ended_lane_an_edit_after_the_merge_is_shown_at_the_end_and_ordered_by_its_edit -->
  <!-- test: crates/sovereign-shell/src/g32_tests.rs::g32_no_sort_of_the_canvas_compares_an_edit_or_creation_time -->
- **A correction to v0.0.13's notes: Sovereign looks for personal data on the phone too**, after you log in and
  after each sync, while the app is open. v0.0.13's notes said « On the desktop ».
  <!-- test: crates/sovereign-core/tests/c_sweep_sw1_host_origins.rs::sw1_the_phone_sweeps_after_login_and_sync_and_on_no_timer -->
  <!-- test: frontend/src/lib/components/mobile/MobilePiiLabels.svelte.test.ts::says the count in words while suspected values wait -->

## Personal data

- **A secret you remove is removed on every device.** Its value is emptied before the removal travels; Previous
  values keeps a line saying which device removed it and when, without the value, and offers no Restore.
  Dismissing a finding stays a gesture of its own.
  <!-- test: crates/sovereign-p2p/tests/removed_secret_previous_values.rs::removing_a_record_empties_its_value_before_it_travels -->
  <!-- test: crates/sovereign-p2p/tests/removed_secret_previous_values.rs::a_removal_that_arrives_keeps_the_line_without_the_value -->
  <!-- test: crates/sovereign-p2p/tests/removed_secret_previous_values.rs::a_restore_never_writes_a_value_into_a_record_she_removed_here -->
  <!-- test: crates/sovereign-p2p/tests/removed_secret_previous_values.rs::a_dismissal_that_arrives_keeps_the_sealed_value -->
  <!-- test: crates/sovereign-shell/tests/c_pii_removed_everywhere.rs::a_stored_secret_she_removes_opens_on_no_device -->
  <!-- test: crates/sovereign-shell/src/removed_secret_shell_tests.rs::a_removed_secrets_line_is_listed_and_offers_no_restore -->
- **A review that stops half-way still does the rest**: when a document changed since it was read, the others are
  done, and Sovereign says how many were left and which button to press again. On the phone, the rows left stay
  selected.
  <!-- test: crates/sovereign-ai/src/pii/c_sweep_sw10_tests.rs::sw10_a_dismissal_stopped_half_way_is_completed_by_doing_it_again -->
  <!-- test: crates/sovereign-ai/src/pii/c_sweep_sw10_tests.rs::sw10_the_words_for_what_was_left_name_the_button -->
  <!-- test: crates/sovereign-shell/src/c_sweep_sw10_shell_tests.rs::sw10_the_shell_says_what_a_dismissal_left_and_names_its_button -->
  <!-- test: frontend/src/lib/components/PiiReviewGroups.sw10.svelte.test.ts::« Dismiss selected » left two documents: the sentence names it, as an alert -->
  <!-- test: frontend/src/lib/components/PiiReviewGroups.sw10.svelte.test.ts::the rows whose documents were left stay selected; the others are not -->

## Documents and the browser

- **The notice after the copy of your images and videos is no longer lost** when a sync comes before the copy
  that starts at the unlock: the copy runs once, and its report reaches the notice whichever starts it.
  <!-- test: crates/sovereign-docs/tests/me5_media_pass_once.rs::me5_received_state_first_its_pass_is_the_one_reported -->
  <!-- test: crates/sovereign-docs/tests/me5_media_pass_once.rs::me5_pass_at_unlock_first_its_pass_is_the_one_reported -->
- **« Save page » follows a merge**: when the thread it saves into was merged, the page goes into the thread it was
  merged into.
  <!-- test: crates/sovereign-shell/src/wb1_save_page_tests.rs::wb1_a_page_saved_while_the_first_thread_is_merged_goes_into_its_live_end -->
  <!-- test: crates/sovereign-shell/src/wb1_save_page_tests.rs::wb1_a_page_saved_through_a_chain_of_merges_goes_into_the_live_end -->
  <!-- test: crates/sovereign-shell/src/wb1_save_page_tests.rs::wb1_with_the_first_thread_live_the_page_goes_into_it_as_today -->

## Each persona keeps to its own area

- **Mail keeps to its persona.** Each persona's accounts, mail, contacts, passwords, trusted authorities and log
  lines are its own; neither persona finds the other's.
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm16_threads.rs::cm16_two_personas_share_no_conversation_nor_contact -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm21_password.rs::cm21_another_persona_does_not_find_her_password -->
  <!-- test: crates/sovereign-comms/tests/mail_engine/cm6_cursors.rs::cm6_cursors_are_kept_per_persona -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg6_consents.rs::lg6_another_persona_reads_nothing_of_them -->
  <!-- test: crates/sovereign-comms/tests/mail_gate/lg7_log.rs::lg7_a_request_is_written_in_its_own_personas_log_never_in_anothers -->

## Dependencies and documentation

- **Libraries updated for published security advisories:** `url` 2.5.9 (RUSTSEC-2026-0592), `cookie` 0.18.3
  (RUSTSEC-2026-0594) and `snow` 0.9.7 (RUSTSEC-2026-0626). No advisory is accepted for them.
  <!-- no-claim -->
- **The specification gains a chapter of functions** (chapter 16): every function a person can have Sovereign do,
  and how the desktop, the phone and a sentence to the assistant reach it, failures included.
  <!-- no-claim -->

## On the desktop

- **The release files carry no path of the computer that built them.**
  <!-- manual: doc/plans/RELEASE-v0.0.14-checklist.md §5 -->

## Known issues

- **On Windows, the first opening of a new account's database can rarely fail** with « … could not be
  opened: … Access is denied ». Trying again works.
  <!-- no-claim -->

## Known limitations

- **Mail is on the desktop only, and read-only.** Nothing is sent and nothing is written to your mail server.
  Mail on the phone, and sending, come in a later release.
- **A message you read in Sovereign is read on that device only**: it is not marked read on the server, nor on
  your other devices.
- **Two accounts at most, and the address is the login**: a server whose login is not your address cannot be
  added. A server on your own network is not reached.
- **Spam and trash:** where a server marks neither its spam nor its trash folder, Sovereign recognises them by
  their English names only, so a folder named « Corbeille » or « Papierkorb » is fetched. Sovereign is available in
  English only for now.
- **The sender's verdict:** « verified » rests on the result line your mail provider writes when it receives a
  message, recognised by where it stands. It does not cover a message that did not pass through the provider's
  reception (one imported, or placed in a folder by another program), and each provider's way of writing that line
  has been read in a few of its messages only. A verdict is given when a message is fetched and kept; it is not
  given again when Sovereign's rules change. To be widened in v0.0.15.
- **Mail from a sender whose domain publishes no DMARC policy is shown in « Not recognized »**, also when it comes
  from a person you know.
- **On a server that does not announce `UIDNEXT`**, an old message that holds a folder's highest UID is fetched by
  the next sync, although it is older than the first month.
- **A message filed into a thread shows « In {thread} » in the inbox**; the thread's lane on the canvas does not
  show it in this release. A document made from a message is in its thread's lane.
- **In « Messages too large », a folder's name outside plain ASCII** is shown as the server encodes it.
- **Opening a very long message can make the app slow.** To be addressed in v0.0.15.
- **Sovereign does not yet limit how much a mail server you added can make it keep.** To be addressed in v0.0.15.
- **If the files where Sovereign keeps your mail cannot be opened** (for instance after a power loss while they
  were being written), mail stays off and nothing says so. To be addressed in v0.0.15. Your
  messages stay on your mail provider's server.
- **Guardian recovery:** the count of guardians shown as ready can be higher than the number of shares that will
  actually help a recovery: a guardian who is enrolled twice, or who acts in bad faith, can leave fewer usable
  shares than the count says. Until then, enrol each guardian once: if an enrolment ends with a time-out, the share
  may already be stored, and enrolling the same person again can lose it. And a single wrong share from one
  guardian makes a recovery fail rather than trying the other guardians' shares. Both are to be addressed in
  v0.0.15.
- **Keys in memory:** Sovereign's key types erase themselves from memory when they are dropped, but some temporary
  copies made while keys are derived or used are not yet erased. To be addressed in v0.0.15.
- **A very long text pasted into the Chat** (about 120,000 characters or more) can leave the whole window blank
  while that message is on screen.
- **Mixed versions:** a document made from a mail on a v0.0.14 device is kept by a v0.0.13 device with its trust,
  but its origin there reads as the device that sent it. A device still on v0.0.12 does not sync documents with
  newer ones, may announce conflicts that did not happen, and a merge made on it still deletes the source thread.
  Update every device.
- **The media copy:** no screen lists what could not be copied, so you learn how many, not which, and no document
  shows its images yet. A file above 4 GiB is not copied.
- **Accessibility:** on the desktop, the canvas's cards, a card's menu, the taskbar and most windows' own controls
  are not reached by a screen reader or the keyboard yet (see Accessibility above). With a screen reader, a lane's
  label is not reached either, so its menu does not open from it. On the phone, provenance is shown by colour only.
- **Contrast:** on the desktop, the taskbar's launcher letters and the assistant's bubble styles do not all reach
  4.5:1 yet, and the thin scrollbar does not reach 3:1 in the dark theme.
- **In a conversation with the assistant** (rather than a direct request), a write is proposed by the names the
  model used and looked up again after you approve.
- **Undo through the assistant** is for a merge only; a rename or a move is undone by hand. The assistant does
  not export or import files.
- **Two desktops editing the same document at the same time**: the last save wins, and the other text is kept in
  the document's History. Merging both is planned for a later release.
- **The assistant reads requests in English.** When several documents share a title, it does not pick one: act
  from the document itself on the canvas.
- **The personal-data search** finds values by their patterns only.
- **A computer clock set wrong can empty the trash early**: the 30 days are counted on this device's clock.
- **The desktop has no lock and no log out yet**; the session stays open until you quit.
- **The device name, the clipboard clearing and the trash's "already in the trash" message** are desktop-only for
  now.
- **A slow phone can stay on « Loading... »** when it starts: the screen asks three times, 7 seconds apart,
  whether the app is ready, then stops asking.
- **The phone cannot look up names**: it syncs on the local network and with devices given by IP address, not
  through servers given by name.
- **Markdown marks stay visible** (`#`, `**`, `[…](…)`), dimmed beside the formatting they produce, and there is
  no formatting toolbar yet.
- **Restoring from a crowd backup** does not yet recognise the passphrase of accounts created since v0.0.8.
  Guardian access recovery is not affected.
- **The embedded browser's protections are being reworked**; treat it as an ordinary browser.
- **Bulk import and the guardian app are not part of the download assets**: build them from source (see
  `doc/RELEASE.md`).
- **No GPU acceleration** in the desktop app.
- **An old plain-text document whose whole text is a JSON object with a `body` field** is read as that field
  alone, on both desktop and phone.
- **When a phone joins an existing account**, its password fields have no "show" button yet. They stay hidden
  while you type.

## Downloads

| File | What it is |
|---|---|
| `sovereign.exe` | Desktop app for Windows (native shell, CPU-only) |
| `sovereign-linux-x86_64` | Desktop app for Linux (native shell) |
| `sovereign-v0.0.14.apk` | Android app (debug-signed) |
| `SHA256SUMS` | Checksums for the files above |

**Linux under X11 needs `libxkbcommon-x11`** (`libxkbcommon-x11-0` on Debian and Ubuntu); without
it the desktop app says so and stops. Under Wayland it is not needed.

How each file is built, and the checks run before publishing: `doc/RELEASE.md`.

---

*Sovereign GE is developed by Céline Lenoble with Claude (Anthropic).*
