#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub enum BuyRecommendation {
    FullBuy,
    HalfBuy,
    Save,
    Eco,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TeamEconState {
    pub recommendation: BuyRecommendation,
    pub can_full_buy_next: bool,
    pub ally_credits: Vec<u32>,
}

pub fn buy_recommendation_from_credits(credits: &[u32]) -> BuyRecommendation {
    if credits.is_empty() { return BuyRecommendation::Eco; }
    let avg = credits.iter().sum::<u32>() / credits.len() as u32;
    match avg {
        3900.. => BuyRecommendation::FullBuy,
        2500..=3899 => BuyRecommendation::HalfBuy,
        1500..=2499 => BuyRecommendation::Save,
        _ => BuyRecommendation::Eco,
    }
}

pub fn will_afford_full_buy_next(current_credits: u32, won_round: bool) -> bool {
    let income = if won_round { 3000u32 } else { 1900 };
    let loss_bonus = if won_round { 0u32 } else { 3000 };
    current_credits.saturating_add(income).saturating_add(loss_bonus) >= 3900
}

pub fn compute_economy(game_data: &serde_json::Value) -> Option<TeamEconState> {
    let players = game_data["allPlayers"].as_array()?;
    let local_team = game_data["activePlayer"]["team"].as_str()?;

    let ally_credits: Vec<u32> = players
        .iter()
        .filter(|p| p["team"].as_str() == Some(local_team))
        .filter_map(|p| p["remainingMoney"].as_u64().map(|c| c as u32))
        .collect();

    if ally_credits.is_empty() { return None; }

    let recommendation = buy_recommendation_from_credits(&ally_credits);
    let my_credits = game_data["activePlayer"]["remainingMoney"]
        .as_u64().unwrap_or(0) as u32;
    // "win next round" scenario — if saving now and winning, can they full buy?
    let can_full_buy_next = will_afford_full_buy_next(my_credits, true);

    Some(TeamEconState { recommendation, can_full_buy_next, ally_credits })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn recommends_full_buy_on_high_credits() {
        let credits = vec![4000u32, 4200, 3950, 3800, 4100];
        assert_eq!(buy_recommendation_from_credits(&credits), BuyRecommendation::FullBuy);
    }

    #[test]
    fn recommends_half_buy_on_medium_credits() {
        let credits = vec![3000u32, 2800, 3100, 2900, 3200];
        assert_eq!(buy_recommendation_from_credits(&credits), BuyRecommendation::HalfBuy);
    }

    #[test]
    fn recommends_save_on_low_credits() {
        let credits = vec![2000u32, 1800, 2100, 1900, 2000];
        assert_eq!(buy_recommendation_from_credits(&credits), BuyRecommendation::Save);
    }

    #[test]
    fn recommends_eco_on_very_low_credits() {
        let credits = vec![800u32, 900, 750, 1200, 600];
        assert_eq!(buy_recommendation_from_credits(&credits), BuyRecommendation::Eco);
    }

    #[test]
    fn can_full_buy_next_after_save_with_loss_bonus() {
        // 4000 saved + 1900 income + 3000 loss bonus = 8900 — can full buy
        assert!(will_afford_full_buy_next(4000, false));
    }

    #[test]
    fn cannot_full_buy_next_after_spending_all() {
        // 0 + 3000 win income = 3000 — cannot full buy (need 3900)
        assert!(!will_afford_full_buy_next(0, true));
    }

    #[test]
    fn compute_economy_returns_none_on_missing_credits_data() {
        let data = json!({
            "allPlayers": [],
            "activePlayer": { "team": "ORDER" }
        });
        assert!(compute_economy(&data).is_none());
    }

    #[test]
    fn compute_economy_returns_state_for_valid_data() {
        let data = json!({
            "allPlayers": [
                { "team": "ORDER", "remainingMoney": 4000 },
                { "team": "ORDER", "remainingMoney": 4200 },
                { "team": "ORDER", "remainingMoney": 3950 },
                { "team": "ORDER", "remainingMoney": 3800 },
                { "team": "ORDER", "remainingMoney": 4100 }
            ],
            "activePlayer": { "team": "ORDER", "remainingMoney": 4000 }
        });
        let state = compute_economy(&data);
        assert!(state.is_some());
        let state = state.unwrap();
        assert_eq!(state.recommendation, BuyRecommendation::FullBuy);
        assert_eq!(state.ally_credits.len(), 5);
        assert!(state.can_full_buy_next); // 4000 + 3000 win = 7000 >= 3900
    }

    #[test]
    fn compute_economy_can_full_buy_next_false_on_low_credits() {
        let data = json!({
            "allPlayers": [
                { "team": "ORDER", "remainingMoney": 800 }
            ],
            "activePlayer": { "team": "ORDER", "remainingMoney": 800 }
        });
        let state = compute_economy(&data).unwrap();
        // 800 + 3000 win = 3800 < 3900
        assert!(!state.can_full_buy_next);
    }
}
