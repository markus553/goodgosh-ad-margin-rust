# GOOD GOSH! Ad Margin for Rust

A dependency-free, offline calculator for ecommerce teams budgeting first-order acquisition after full refunds.

```rust
use goodgosh_ad_margin::{first_order_targets, Inputs};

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
assert_eq!(targets.break_even_cpa_pence, 2360);
assert_eq!(targets.target_cpa_pence, 1560);
# Ok::<(), goodgosh_ad_margin::InputError>(())
```

Use amounts net of tax and enter return rates in basis points (2,000 = 20%). Dispatch costs and payment fees are assumed unrecoverable. CPA ceilings round down to whole pence, including for losses; a negative result means a shortfall, not spend. Net ROAS compares retained order revenue with the target CPA and is omitted when the target CPA is not positive. The model excludes overhead, attribution, repeat purchases and partial refunds.

Run `cargo test` or `cargo run --example first_order`.

[GOOD GOSH! calculator guide and worked example](https://goodgosh.studio/return-adjusted-ad-budget/)

Licensed under Apache-2.0.
