use tracing::debug;

use crate::jellyfin_api::JellyfinClient;

impl JellyfinClient {
    /// Reports playback status to Jellyfin (`/Sessions/Playing*`).
    /// Never fails audio playback when unreachable.
    pub async fn report_playback(&self, raw_item_id: &str, state: &str, position_ms: u64) {
        let Ok((base_url, token, _)) = self.active_endpoint().await else {
            return;
        };

        let endpoint = match state {
            "playing" | "buffering" => "/Sessions/Playing/Progress",
            "paused" => "/Sessions/Playing/Progress",
            "stopped" => "/Sessions/Playing/Stopped",
            _ => "/Sessions/Playing/Progress",
        };

        let body = serde_json::json!({
            "ItemId": raw_item_id,
            "PositionTicks": position_ms.saturating_mul(10_000),
            "IsPaused": state == "paused",
            "PlayMethod": "DirectPlay",
        });

        let url = format!("{base_url}{endpoint}");
        let res = self
            .apply_headers(self.http().post(&url).json(&body), Some(&token))
            .send()
            .await;

        match res {
            Ok(r) if !r.status().is_success() => {
                debug!("Jellyfin playback report {endpoint} returned {}", r.status());
            }
            Err(err) => {
                debug!("Jellyfin playback report failed: {err}");
            }
            _ => {}
        }
    }
}
