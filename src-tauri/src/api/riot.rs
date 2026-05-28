use super::ApiError;
use serde::{Deserialize, Serialize};

pub fn routing(region: &str) -> &'static str {
    match region {
        "na" | "latam" | "br" => "americas",
        "eu" => "europe",
        "ap" | "kr" => "asia",
        _ => "americas",
    }
}

pub fn platform(region: &str) -> &'static str {
    match region {
        "na"    => "na1",
        "eu"    => "euw1",
        "ap"    => "ap1",
        "kr"    => "kr",
        "latam" => "la1",
        "br"    => "br1",
        _       => "na1",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInfo {
    pub puuid: String,
    pub game_name: String,
    pub tag_line: String,
}

#[derive(Deserialize)]
struct AccountResponse {
    puuid: String,
    #[serde(rename = "gameName")]
    game_name: String,
    #[serde(rename = "tagLine")]
    tag_line: String,
}

pub async fn get_account(
    client: &reqwest::Client,
    region: &str,
    name: &str,
    tag: &str,
    api_key: &str,
) -> Result<AccountInfo, ApiError> {
    let routing = routing(region);
    let url = format!(
        "https://{routing}.api.riotgames.com/riot/account/v1/accounts/by-riot-id/{name}/{tag}"
    );
    let resp = client
        .get(&url)
        .header("X-Riot-Token", api_key)
        .send()
        .await?;

    if resp.status() == 404 { return Err(ApiError::NotFound(format!("{name}#{tag}"))); }
    if resp.status() == 429 { return Err(ApiError::RateLimited); }
    if !resp.status().is_success() { return Err(ApiError::Unavailable); }

    let body: AccountResponse = resp.json().await?;
    Ok(AccountInfo { puuid: body.puuid, game_name: body.game_name, tag_line: body.tag_line })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_maps_correctly() {
        assert_eq!(routing("na"), "americas");
        assert_eq!(routing("eu"), "europe");
        assert_eq!(routing("kr"), "asia");
        assert_eq!(routing("ap"), "asia");
        assert_eq!(routing("br"), "americas");
        assert_eq!(routing("latam"), "americas");
    }

    #[test]
    fn platform_maps_correctly() {
        assert_eq!(platform("na"), "na1");
        assert_eq!(platform("eu"), "euw1");
        assert_eq!(platform("kr"), "kr");
    }
}
