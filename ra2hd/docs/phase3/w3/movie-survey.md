# Electron HD movies: facts for W3 (survey 2026-12-09)

- Pack: /Users/Aone/RA2remaster/ra2-hd/.local/media/hd-movies/downloaded-1080p-r1/manifest.json (hd-movie-pack-v1),
  136 entries (80 ra2, 56 yr; 53 full screen, 83 radar), 5.2 GB.
  Entry: edition, id (lowercase Bink stem, e.g. a01_p01e), original{sha256, member, language, durationSeconds},
  file{path, bytes, sha256}, video{codec h264, width, height, frames, fpsNumerator, fpsDenominator}, audio{strategy},
  subtitles{strategy game|none, timelineSha256}, timeline[{original, media}].
- Selection: edition + id + original.sha256 (src/offline/hdMovies.ts:52-82); any mismatch keeps the original.
- Full screen 1440x1080 60 fps, AAC stereo 44.1 kHz; radar 560x440 15 fps, AAC mono 22.05 kHz.
- Options: checkbox HD:Movies, default on, per edition.
- Subtitles: TS data {start,end,key} per track (src/gui/campaign/CampaignSubtitleTracks.ts, CampaignSoviet02Subtitles.ts,
  CampaignCompletionSubtitles.ts), keys hd:movie:<track>:NN in public/res/locale/{en-US,zh-CN,zh-TW}.json.
  RA2 tracks keyed by bare id, YR by yr_<id>. Full screen: centred, bottom max(76px,8vh), #fffbdc on #000a,
  600 weight; radar: left of radar, right aligned, 13px.
- Ducking: music 0 for full screen / paused transmissions, 0.3 for plain transmissions; full screen pauses the game.
