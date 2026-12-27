//! Priority fee of Solana transactions. Without one, a transaction can wait until it expires when the cluster is
//! busy. `getRecentPrioritizationFees` gives the lowest price that landed in each recent block on the same
//! accounts. It is 0 on most days, so the lower limit counts then.

use serde_json::Value;

use super::sol::FEE_PER_SIGNATURE;

pub const COMPUTE_BUDGET_PROGRAM: &str = "ComputeBudget111111111111111111111111111111";
/// Compute units of a SOL transfer, and of a token transfer that also creates and closes a token account.
/// A transaction pays for its whole limit.
pub const TRANSFER_UNITS: u32 = 1_000;
pub const TOKEN_UNITS: u32 = 120_000;
/// Micro-lamports per compute unit when the cluster is quiet: three of four transactions that set a price on
/// mainnet paid about this or less in December 2026.
const MIN_PRICE: u64 = 100_000;
/// The most that a transaction pays for priority: 0.001 SOL.
const MAX_LAMPORTS: u64 = 1_000_000;
const MICRO: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriorityFee {
    units: u32,
    /// Micro-lamports per compute unit.
    price: u64,
}

impl PriorityFee {
    /// From the answer of `getRecentPrioritizationFees`: the price that three of four recent blocks took.
    pub fn from_recent(recent: &Value, units: u32) -> Self {
        let mut prices: Vec<u64> =
            recent.as_array().into_iter().flatten().filter_map(|b| b.get("prioritizationFee").and_then(Value::as_u64)).collect();
        prices.sort_unstable();
        let recent = prices.get(prices.len() * 3 / 4).copied().unwrap_or(0);
        Self { units, price: recent.clamp(MIN_PRICE, MAX_LAMPORTS * MICRO / u64::from(units)) }
    }

    /// Lamports of a transaction with `signatures` signers, as the cluster takes them.
    pub fn total(&self, signatures: u64) -> u64 {
        signatures * FEE_PER_SIGNATURE + (u64::from(self.units) * self.price).div_ceil(MICRO)
    }

    /// Data of `SetComputeUnitLimit` and `SetComputeUnitPrice`. The instructions use no accounts.
    pub fn instructions(&self) -> [Vec<u8>; 2] {
        let mut limit = vec![2];
        limit.extend_from_slice(&self.units.to_le_bytes());
        let mut price = vec![3];
        price.extend_from_slice(&self.price.to_le_bytes());
        [limit, price]
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn recent(prices: &[u64]) -> Value {
        prices.iter().enumerate().map(|(i, p)| json!({ "slot": i, "prioritizationFee": p })).collect()
    }

    #[test]
    fn price_follows_the_cluster_inside_its_limits() {
        assert_eq!(PriorityFee::from_recent(&recent(&[0; 150]), TOKEN_UNITS).price, MIN_PRICE, "a quiet cluster");
        assert_eq!(PriorityFee::from_recent(&Value::Null, TOKEN_UNITS).price, MIN_PRICE, "a node without the method");
        assert_eq!(PriorityFee::from_recent(&recent(&[0, 150_000, 180_000, 170_000]), TOKEN_UNITS).price, 180_000);
        let spike = PriorityFee::from_recent(&recent(&[u64::MAX; 5]), TOKEN_UNITS);
        assert!(spike.total(2) <= 10_000 + MAX_LAMPORTS, "{}", spike.total(2));
    }

    #[test]
    fn total_and_instructions() {
        let f = PriorityFee { units: 1_000, price: 20_500 };
        assert_eq!(f.total(1), 5_021, "part lamports round up");
        assert_eq!(f.instructions(), [vec![2, 0xe8, 3, 0, 0], vec![3, 0x14, 0x50, 0, 0, 0, 0, 0, 0]]);
    }
}
