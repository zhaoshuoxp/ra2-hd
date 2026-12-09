//! Loading owner (F12): map-load pipeline — init, init helpers, the loading
//! pump/session, native composition, progress rows, and the install
//! transition into InGame.

pub(crate) mod campaign_presentation;
// RA2 HD fork, phase 3: YR briefing text around the projection.
pub(crate) mod ra2hd_briefing_wrap;
pub(crate) mod composition;
pub(crate) mod fresh_scenario;
pub(crate) mod init;
pub(crate) mod init_helpers;
pub(crate) mod progress_row;
pub(crate) mod pump;
pub(crate) mod transitions;
