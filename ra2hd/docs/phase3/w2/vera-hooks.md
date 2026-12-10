# VERA hook points for W2/W3 (survey 2026-12-09)

- Campaign page: src/app/shell_campaign.rs (open_campaign_page :54, ensure_campaign_art :126, campaign_pointer :181,
  PageEvent::Slid -> set_difficulty :239, commit_campaign_start :531, start_campaign_scenario :609).
  State/layout src/ui/campaign_shell/mod.rs (DIFFICULTY_SLIDER 0x50F, compute_layout :533 shell_layout.ini [0x94],
  compute_ra2_layout :496 slider (177,509,272,21), compute_wide_layout :580, slider_rect :459).
  Paint src/app/frontend/campaign_shell_render.rs push_slider :82-121 (retail TRAKGRIP + slider_frame; campaign-only),
  render_campaign_page :290, frame.under ~:409. Art src/render/main_menu_shell_chrome.rs finish_campaign_shell_art :374.
  Trainer mission list = Ares campaign list (rules/ares_ui_settings.rs:200 ra2hd_mission_list, ui/campaign_shell/ares_list.rs).
  Client catalog ui/campaign_shell/catalog.rs + render_catalog :489 (group/chapter rows).
- Loading: src/app/loading/campaign_presentation.rs (BRIEFING_WRAP_WIDTH 400 :115, briefing_origin :107);
  draw src/app/loading/pump/render.rs build_native_loading_text_draws :210 (briefing :254-281, font.wrap_layout(text,400)).
- Flow: campaign_victory.rs take_campaign_victory :250, map_select :141; match_bootstrap.rs next_mission :480.
  Score dialog 0x103: ui/campaign_score_shell.rs, app/frontend/campaign_score_shell_render.rs:50.
- Movies: App::start_fullscreen_movie src/app/shell_movies_credits.rs:319 (stem + .BIK :347, BinkMovieSurface :360);
  radar src/app/radar_movie.rs:210 enqueue_file; MoviePlayback src/app/movie_playback.rs:141 (Soundtrack from
  surface.file(), MovieAudioStream SPSC f32 ring, connect_with_activity(mixer, rate, channels, vol, active));
  draw movies_credits_render.rs:304, radar_movie.rs:696. Texture Rgba8UnormSrgb via batch.create_updatable_texture.
