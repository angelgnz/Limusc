use tracing::debug;

use crate::plex_api::PlexClient;

impl PlexClient {
    /// Reports playback progress and scrobbling state to Plex Media Server (`/:timeline`).
    /// Never fails the audio pipeline when offline or unreachable.
    pub async fn report_timeline(
        &self,
        rating_key: &str,
        key: &str,
        state: &str,
        time_ms: u64,
        duration_ms: u64,
    ) {
        let Ok((base_uri, token)) = self.active_endpoint().await else {
            return;
        };

        let url = format!(
            "{base_uri}/:/timeline?ratingKey={}&key={}&state={}&time={}&duration={}&X-Plex-Token={}",
            urlencoding::encode(rating_key),
            urlencoding::encode(key),
            urlencoding::encode(state),
            time_ms,
            duration_ms,
            urlencoding::encode(&token),
        );

        let res = self
            .apply_plex_headers(self.http().get(&url), Some(&token))
            .send()
            .await;
        match res {
            Ok(r) if !r.status().is_success() => {
                debug!("Plex timeline returned status {}", r.status());
            }
            Err(err) => {
                debug!("Plex timeline request failed: {err}");
            }
            _ => {}
        }
    }
}
