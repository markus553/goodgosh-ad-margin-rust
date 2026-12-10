#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

const BASIS: i64 = 10_000;
const MAX_PENCE: i64 = 100_000_000;

/// First-order costs and revenue in pence, with the refund rate in basis points.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Inputs {
    pub order_pence: i64,
    pub dispatch_pence: i64,
    pub product_pence: i64,
    pub payment_fee_pence: i64,
    pub return_cost_pence: i64,
    pub recovered_product_pence: i64,
    pub profit_pence: i64,
    pub return_rate_bps: i64,
}

/// Expected values are in fractional pence; CPA ceilings are floored to whole pence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Targets {
    pub expected_retained_revenue_pence: f64,
    pub expected_contribution_pence: f64,
    pub break_even_cpa_pence: i64,
    pub target_cpa_pence: i64,
    pub can_meet_profit_with_paid_acquisition: bool,
    pub min_net_roas: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputError {
    MoneyOutOfRange,
    ReturnRateOutOfRange,
    RecoveryExceedsProductCost,
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::MoneyOutOfRange => "money must be between 0 and 100,000,000 pence",
            Self::ReturnRateOutOfRange => "return rate must be between 0 and 10,000 basis points",
            Self::RecoveryExceedsProductCost => "recovery exceeds original product cost",
        })
    }
}

impl std::error::Error for InputError {}

/// Calculates first-order CPA ceilings after full refunds.
///
/// A negative ceiling is a shortfall, not a spend recommendation.
pub fn first_order_targets(input: Inputs) -> Result<Targets, InputError> {
    let Inputs {
        order_pence, dispatch_pence, product_pence, payment_fee_pence,
        return_cost_pence, recovered_product_pence, profit_pence, return_rate_bps,
    } = input;
    if [order_pence, dispatch_pence, product_pence, payment_fee_pence,
        return_cost_pence, recovered_product_pence, profit_pence]
        .into_iter().any(|amount| !(0..=MAX_PENCE).contains(&amount))
    {
        return Err(InputError::MoneyOutOfRange);
    }
    if !(0..=BASIS).contains(&return_rate_bps) {
        return Err(InputError::ReturnRateOutOfRange);
    }
    if recovered_product_pence > product_pence {
        return Err(InputError::RecoveryExceedsProductCost);
    }

    let retained = order_pence * (BASIS - return_rate_bps);
    let contribution = retained - (dispatch_pence + product_pence + payment_fee_pence) * BASIS
        - (return_cost_pence - recovered_product_pence) * return_rate_bps;
    let target = (contribution - profit_pence * BASIS).div_euclid(BASIS);
    let viable = target > 0;
    Ok(Targets {
        expected_retained_revenue_pence: retained as f64 / BASIS as f64,
        expected_contribution_pence: contribution as f64 / BASIS as f64,
        break_even_cpa_pence: contribution.div_euclid(BASIS),
        target_cpa_pence: target,
        can_meet_profit_with_paid_acquisition: viable,
        min_net_roas: viable.then(|| retained as f64 / (BASIS * target) as f64),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Inputs {
        Inputs { order_pence: 6500, dispatch_pence: 500, product_pence: 2300,
            payment_fee_pence: 200, return_cost_pence: 700, recovered_product_pence: 1500,
            profit_pence: 800, return_rate_bps: 2000 }
    }

    #[test]
    fn agrees_with_studio_example() {
        let out = first_order_targets(example()).unwrap();
        assert_eq!(out.expected_retained_revenue_pence, 5200.0);
        assert_eq!(out.expected_contribution_pence, 2360.0);
        assert_eq!(out.break_even_cpa_pence, 2360);
        assert_eq!(out.target_cpa_pence, 1560);
        assert!(out.can_meet_profit_with_paid_acquisition);
        assert!((out.min_net_roas.unwrap() - 10.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn no_returns() {
        let out = first_order_targets(Inputs { return_rate_bps: 0, ..example() }).unwrap();
        assert_eq!(out.break_even_cpa_pence, 3500);
        assert_eq!(out.target_cpa_pence, 2700);
    }

    #[test]
    fn all_orders_returned() {
        let out = first_order_targets(Inputs { return_rate_bps: 10000, ..example() }).unwrap();
        assert_eq!(out.expected_retained_revenue_pence, 0.0);
        assert_eq!(out.break_even_cpa_pence, -2200);
        assert!(!out.can_meet_profit_with_paid_acquisition);
        assert_eq!(out.min_net_roas, None);
    }

    #[test]
    fn floors_a_fractional_loss() {
        let out = first_order_targets(Inputs { return_cost_pence: 1, return_rate_bps: 1,
            ..Inputs::default() }).unwrap();
        assert_eq!(out.expected_contribution_pence, -0.0001);
        assert_eq!(out.break_even_cpa_pence, -1);
        assert_eq!(out.target_cpa_pence, -1);
    }

    #[test]
    fn zero_target_is_not_viable() {
        let out = first_order_targets(Inputs::default()).unwrap();
        assert_eq!(out.target_cpa_pence, 0);
        assert!(!out.can_meet_profit_with_paid_acquisition);
        assert_eq!(out.min_net_roas, None);
    }

    #[test]
    fn rejects_invalid_costs() {
        for order_pence in [-1, MAX_PENCE + 1, i64::MAX] {
            assert_eq!(first_order_targets(Inputs { order_pence, ..example() }),
                Err(InputError::MoneyOutOfRange));
        }
    }

    #[test]
    fn rejects_invalid_return_rates() {
        for return_rate_bps in [-1, 10001] {
            assert_eq!(first_order_targets(Inputs { return_rate_bps, ..example() }),
                Err(InputError::ReturnRateOutOfRange));
        }
    }

    #[test]
    fn rejects_impossible_recovery() {
        assert_eq!(first_order_targets(Inputs { recovered_product_pence: 2400, ..example() }),
            Err(InputError::RecoveryExceedsProductCost));
    }

    #[test]
    fn handles_maximum_inputs_without_overflow() {
        let out = first_order_targets(Inputs { order_pence: MAX_PENCE, dispatch_pence: MAX_PENCE,
            product_pence: MAX_PENCE, payment_fee_pence: MAX_PENCE, return_cost_pence: MAX_PENCE,
            recovered_product_pence: 0, profit_pence: MAX_PENCE, return_rate_bps: BASIS }).unwrap();
        assert_eq!(out.target_cpa_pence, -5 * MAX_PENCE);
    }
}
