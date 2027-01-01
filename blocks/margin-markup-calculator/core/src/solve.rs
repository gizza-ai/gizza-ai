//! Cost and price from any two of the five values.
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

/// What was entered, in the order of the page. Margin and markup are shares: 2/5 for 40%.
#[derive(Clone, Debug)]
pub enum Given {
    CostPrice(BigRational, BigRational),
    CostProfit(BigRational, BigRational),
    CostMargin(BigRational, BigRational),
    CostMarkup(BigRational, BigRational),
    PriceProfit(BigRational, BigRational),
    PriceMargin(BigRational, BigRational),
    PriceMarkup(BigRational, BigRational),
    ProfitMargin(BigRational, BigRational),
    ProfitMarkup(BigRational, BigRational),
    /// Only a margin: there are no amounts.
    Margin(BigRational),
    Markup(BigRational),
}

const IMPOSSIBLE_MARGIN: &str = "A margin of 100% or more is impossible with a cost above zero, because the profit is then less than the price. Write a margin below 100%, or use markup, which can be more than 100%.";
const LOW_MARKUP: &str = "A markup below -100% is impossible, because the price would be negative. Write a markup of -100% or more.";

fn one() -> BigRational {
    BigRational::one()
}

/// The cost and the price without tax. Neither is negative and they are not both zero.
/// For a margin or markup alone the price or the cost is 1.
pub fn solve(given: &Given) -> Result<(BigRational, BigRational), String> {
    use Given::*;
    let percent = match given {
        CostMargin(_, m) | PriceMargin(_, m) | ProfitMargin(_, m) | Margin(m) => {
            let limit = if matches!(given, PriceMargin(..) | ProfitMargin(..)) { *m > one() } else { *m >= one() };
            if limit {
                return Err(IMPOSSIBLE_MARGIN.into());
            }
            Some(("margin", m))
        }
        CostMarkup(_, k) | PriceMarkup(_, k) | ProfitMarkup(_, k) | Markup(k) => {
            if *k < -one() {
                return Err(LOW_MARKUP.into());
            }
            Some(("markup", k))
        }
        _ => None,
    };
    match given {
        CostPrice(a, _) | CostProfit(a, _) | CostMargin(a, _) | CostMarkup(a, _) if a.is_negative() => {
            return Err("The cost is negative. Write the cost as a positive amount.".into());
        }
        CostPrice(_, p) | PriceProfit(p, _) | PriceMargin(p, _) | PriceMarkup(p, _) if p.is_negative() => {
            return Err("The price is negative. Write the price as a positive amount.".into());
        }
        CostMargin(a, _) | CostMarkup(a, _) if a.is_zero() => {
            return Err("With a cost of 0, no price follows from a margin or markup. Enter the cost and the price.".into());
        }
        PriceMargin(p, _) | PriceMarkup(p, _) if p.is_zero() => {
            return Err("With a price of 0, no cost follows from a margin or markup. Enter the cost and the price.".into());
        }
        PriceMarkup(_, k) if *k == -one() => {
            return Err("A markup of -100% means a price of 0, but the price is more. Check the markup.".into());
        }
        ProfitMargin(g, s) | ProfitMarkup(g, s) => {
            let name = percent.map_or("margin", |(name, _)| name);
            if g.is_zero() || s.is_zero() {
                return Err(format!("With a profit or a {name} of 0, the cost and the price can be any amount. Enter the cost or the price."));
            }
            if g.is_negative() != s.is_negative() {
                return Err(format!("The profit and the {name} must both be positive, or both negative for a loss."));
            }
        }
        _ => {}
    }
    let (cost, price) = match given.clone() {
        CostPrice(c, p) => (c, p),
        CostProfit(c, g) => {
            let p = &c + g;
            (c, p)
        }
        CostMargin(c, m) => {
            let p = &c / (one() - m);
            (c, p)
        }
        CostMarkup(c, k) => {
            let p = &c * (one() + k);
            (c, p)
        }
        PriceProfit(p, g) => (&p - g, p),
        PriceMargin(p, m) => (&p * (one() - m), p),
        PriceMarkup(p, k) => (&p / (one() + k), p),
        ProfitMargin(g, m) => {
            let p = &g / m;
            (&p - g, p)
        }
        ProfitMarkup(g, k) => {
            let c = &g / k;
            (c.clone(), c + g)
        }
        Margin(m) => (one() - m, one()),
        Markup(k) => (one(), one() + k),
    };
    if cost.is_negative() {
        return Err("The profit is more than the price, so the cost would be negative. Write a profit that is not more than the price without tax.".into());
    }
    if price.is_negative() {
        return Err("The loss is more than the cost, so the price would be negative. Write a smaller loss.".into());
    }
    if cost.is_zero() && price.is_zero() {
        return Err("The cost and the price are both 0, so there is nothing to calculate. Enter a cost or a price above 0.".into());
    }
    Ok((cost, price))
}

/// Profit as a share of the price. None if the price is 0.
pub fn margin(cost: &BigRational, price: &BigRational) -> Option<BigRational> {
    (!price.is_zero()).then(|| (price - cost) / price)
}

/// Profit as a share of the cost. None if the cost is 0.
pub fn markup(cost: &BigRational, price: &BigRational) -> Option<BigRational> {
    (!cost.is_zero()).then(|| (price - cost) / cost)
}

