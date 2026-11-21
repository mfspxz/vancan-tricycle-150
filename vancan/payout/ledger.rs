/// Payout Ledger implementation.
/// RULE: Append-only. No updates or deletes. 
/// Corrections are handled by adding a new entry with a reason.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerEntryType {
    InitialPayout,
    Correction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
    pub entry_id: u64,
    pub lot_id: String,
    pub amount_cents: i64, // Positive for credit, negative for debit
    pub entry_type: LedgerEntryType,
    pub reason: String,
    pub is_simulated: bool,
}

pub struct PayoutLedger {
    entries: Vec<LedgerEntry>,
    next_id: u64,
}

impl PayoutLedger {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
        }
    }

    /// Append a new entry to the ledger.
    /// This is the only way to modify the ledger state.
    pub fn record(&mut self, lot_id: String, amount_cents: i64, entry_type: LedgerEntryType, reason: String, is_simulated: bool) -> u64 {
        let id = self.next_id;
        let entry = LedgerEntry {
            entry_id: id,
            lot_id,
            amount_cents,
            entry_type,
            reason,
            is_simulated,
        };
        self.entries.push(entry);
        self.next_id += 1;
        id
    }

    pub fn get_entries(&self) -> &[LedgerEntry] {
        &self.entries
    }

    pub fn balance_for_lot(&self, lot_id: &str) -> i64 {
        self.entries.iter()
            .filter(|e| e.lot_id == lot_id)
            .map(|e| e.amount_cents)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_only_ledger() {
        let mut ledger = PayoutLedger::new();
        
        // Initial payout
        ledger.record(
            "LOT-001".to_string(), 
            331, 
            LedgerEntryType::InitialPayout, 
            "Initial payout for 480c total".to_string(), 
            true
        );

        // Correction: Subtract 31 cents due to miscount
        ledger.record(
            "LOT-001".to_string(), 
            -31, 
            LedgerEntryType::Correction, 
            "Correction: miscount of 31c".to_string(), 
            true
        );

        assert_eq!(ledger.get_entries().len(), 2);
        assert_eq!(ledger.balance_for_lot("LOT-001"), 300);
    }
}
