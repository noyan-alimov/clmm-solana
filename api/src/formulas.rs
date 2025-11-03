use super::error::ClmmError;

pub const Q64: f64 = 18446744073709551616.0; // 2^64
const TICK_BASE: f64 = 1.0001;

fn q64_to_f64(value: u64) -> f64 {
    value as f64
}

fn f64_to_q64(value: f64, round_up: bool) -> Result<u64, ClmmError> {
    if value < 0.0 || value > u64::MAX as f64 {
        return Err(ClmmError::MaxNumExceeds);
    }

    let result = if round_up {
        value.ceil() as u64
    } else {
        value.floor() as u64
    };

    Ok(result)
}

pub fn sqrt_price_from_tick_index(tick: i64) -> Result<u64, ClmmError> {
    let price = f64::powf(TICK_BASE, tick as f64 / 2.0);
    let result = price * Q64;
    f64_to_q64(result, false)
}

pub fn tick_index_from_sqrt_price(sqrt_price: u64) -> i64 {
    let sqrt_price_f64 = q64_to_f64(sqrt_price);
    let sqrt_price_non_q64 = sqrt_price_f64 / Q64;
    let price = sqrt_price_non_q64 * sqrt_price_non_q64;
    (f64::ln(price) / f64::ln(TICK_BASE)).round() as i64
}

pub fn tick_index_to_adheres_to_tick_spacing(tick_index: i64, tick_spacing: u64) -> i64 {
    let tick_spacing_i64 = tick_spacing as i64;
    (tick_index / tick_spacing_i64) * tick_spacing_i64
}

pub fn tick_index_from_sqrt_price_adheres_to_tick_spacing(
    sqrt_price: u64,
    tick_spacing: u64,
) -> i64 {
    let raw_tick = tick_index_from_sqrt_price(sqrt_price);
    tick_index_to_adheres_to_tick_spacing(raw_tick, tick_spacing)
}

fn increasing_sqrt_price_order(sqrt_price0: u64, sqrt_price1: u64) -> (u64, u64) {
    if sqrt_price0 > sqrt_price1 {
        (sqrt_price1, sqrt_price0)
    } else {
        (sqrt_price0, sqrt_price1)
    }
}

pub fn get_delta_a(
    liquidity: u64,
    sqrt_price_current: u64,
    sqrt_price_target: u64,
    round_up: bool,
) -> Result<u64, ClmmError> {
    let (sqrt_price_lower, sqrt_price_upper) =
        increasing_sqrt_price_order(sqrt_price_current, sqrt_price_target);

    let liquidity_f64 = q64_to_f64(liquidity);
    let sqrt_price_lower_f64 = q64_to_f64(sqrt_price_lower);
    let sqrt_price_upper_f64 = q64_to_f64(sqrt_price_upper);

    let numerator = liquidity_f64 * (sqrt_price_upper_f64 - sqrt_price_lower_f64);
    let denominator = sqrt_price_upper_f64 * sqrt_price_lower_f64;

    let result = (numerator * Q64) / denominator;
    f64_to_q64(result, round_up)
}

pub fn get_delta_b(
    liquidity: u64,
    sqrt_price_current: u64,
    sqrt_price_target: u64,
    round_up: bool,
) -> Result<u64, ClmmError> {
    let (sqrt_price_lower, sqrt_price_upper) =
        increasing_sqrt_price_order(sqrt_price_current, sqrt_price_target);

    let liquidity_f64 = q64_to_f64(liquidity);
    let sqrt_price_lower_f64 = q64_to_f64(sqrt_price_lower);
    let sqrt_price_upper_f64 = q64_to_f64(sqrt_price_upper);

    let result = liquidity_f64 * (sqrt_price_upper_f64 - sqrt_price_lower_f64);
    f64_to_q64(result / Q64, round_up)
}

pub fn get_liquidity_from_delta_a(
    delta_a: u64,
    sqrt_price_current: u64,
    sqrt_price_target: u64,
) -> Result<u64, ClmmError> {
    let (sqrt_price_lower, sqrt_price_upper) =
        increasing_sqrt_price_order(sqrt_price_current, sqrt_price_target);

    let delta_a_f64 = q64_to_f64(delta_a);
    let sqrt_price_lower_f64 = q64_to_f64(sqrt_price_lower);
    let sqrt_price_upper_f64 = q64_to_f64(sqrt_price_upper);

    let result = delta_a_f64 * (sqrt_price_upper_f64 * sqrt_price_lower_f64)
        / (sqrt_price_upper_f64 - sqrt_price_lower_f64);
    f64_to_q64(result / Q64, false)
}

pub fn get_liquidity_from_delta_b(
    delta_b: u64,
    sqrt_price_current: u64,
    sqrt_price_target: u64,
) -> Result<u64, ClmmError> {
    let (sqrt_price_lower, sqrt_price_upper) =
        increasing_sqrt_price_order(sqrt_price_current, sqrt_price_target);

    let delta_b_f64 = q64_to_f64(delta_b);
    let sqrt_price_lower_f64 = q64_to_f64(sqrt_price_lower);
    let sqrt_price_upper_f64 = q64_to_f64(sqrt_price_upper);

    let result = delta_b_f64 * Q64 / (sqrt_price_upper_f64 - sqrt_price_lower_f64);
    f64_to_q64(result, false)
}

pub fn get_next_sqrt_price_a_round_up(
    liquidity: u64,
    sqrt_price_current: u64,
    amount_a: u64,
) -> Result<u64, ClmmError> {
    if amount_a == 0 {
        return Ok(sqrt_price_current);
    }

    let liquidity_f64 = q64_to_f64(liquidity);
    let sqrt_price_current_f64 = q64_to_f64(sqrt_price_current);
    let amount_a_f64 = q64_to_f64(amount_a);

    let numerator = (liquidity_f64 * sqrt_price_current_f64) * Q64;
    let denominator = (liquidity_f64 * Q64) + (amount_a_f64 * sqrt_price_current_f64);

    let result = numerator / denominator;
    f64_to_q64(result, true)
}

pub fn get_next_sqrt_price_b_round_down(
    liquidity: u64,
    sqrt_price_current: u64,
    amount_b: u64,
) -> Result<u64, ClmmError> {
    if amount_b == 0 {
        return Ok(sqrt_price_current);
    }

    let liquidity_f64 = q64_to_f64(liquidity);
    let sqrt_price_current_f64 = q64_to_f64(sqrt_price_current);
    let amount_b_f64 = q64_to_f64(amount_b);

    let amount_b_x64 = amount_b_f64 * Q64;
    let delta = amount_b_x64 / liquidity_f64;

    let result = sqrt_price_current_f64 + delta;
    f64_to_q64(result, false)
}
