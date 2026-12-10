use goodgosh_ad_margin::{first_order_targets, InputError, Inputs};

fn main() -> Result<(), InputError> {
    let targets = first_order_targets(Inputs {
        order_pence: 6500,
        dispatch_pence: 500,
        product_pence: 2300,
        payment_fee_pence: 200,
        return_cost_pence: 700,
        recovered_product_pence: 1500,
        profit_pence: 800,
        return_rate_bps: 2000,
    })?;
    println!("Break-even CPA: {}p", targets.break_even_cpa_pence);
    println!("Target CPA: {}p", targets.target_cpa_pence);
    Ok(())
}
