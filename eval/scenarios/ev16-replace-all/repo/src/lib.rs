//! The service clients, one module per service.

/// The billing client.
pub mod billing {
    /// How many times a failed billing call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the billing pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the billing pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the billing pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the billing pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the billing pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the billing pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the billing pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the billing pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the billing pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the billing pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the billing pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the billing pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the billing pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the billing pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the billing pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the billing pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the billing pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the billing pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the billing pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the billing pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The catalog client.
pub mod catalog {
    /// How many times a failed catalog call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the catalog pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the catalog pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the catalog pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the catalog pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the catalog pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the catalog pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the catalog pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the catalog pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the catalog pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the catalog pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the catalog pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the catalog pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the catalog pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the catalog pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the catalog pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the catalog pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the catalog pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the catalog pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the catalog pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the catalog pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The checkout client.
pub mod checkout {
    /// How many times a failed checkout call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the checkout pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the checkout pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the checkout pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the checkout pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the checkout pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the checkout pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the checkout pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the checkout pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the checkout pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the checkout pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the checkout pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the checkout pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the checkout pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the checkout pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the checkout pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the checkout pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the checkout pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the checkout pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the checkout pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the checkout pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The inventory client.
pub mod inventory {
    /// How many times a failed inventory call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the inventory pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the inventory pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the inventory pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the inventory pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the inventory pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the inventory pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the inventory pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the inventory pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the inventory pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the inventory pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the inventory pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the inventory pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the inventory pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the inventory pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the inventory pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the inventory pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the inventory pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the inventory pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the inventory pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the inventory pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The invoices client.
pub mod invoices {
    /// How many times a failed invoices call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the invoices pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the invoices pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the invoices pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the invoices pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the invoices pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the invoices pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the invoices pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the invoices pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the invoices pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the invoices pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the invoices pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the invoices pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the invoices pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the invoices pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the invoices pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the invoices pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the invoices pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the invoices pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the invoices pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the invoices pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The ledger client.
pub mod ledger {
    /// How many times a failed ledger call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the ledger pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the ledger pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the ledger pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the ledger pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the ledger pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the ledger pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the ledger pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the ledger pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the ledger pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the ledger pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the ledger pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the ledger pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the ledger pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the ledger pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the ledger pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the ledger pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the ledger pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the ledger pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the ledger pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the ledger pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The mailer client.
pub mod mailer {
    /// How many times a failed mailer call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the mailer pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the mailer pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the mailer pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the mailer pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the mailer pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the mailer pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the mailer pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the mailer pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the mailer pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the mailer pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the mailer pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the mailer pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the mailer pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the mailer pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the mailer pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the mailer pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the mailer pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the mailer pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the mailer pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the mailer pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The orders client.
pub mod orders {
    /// How many times a failed orders call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the orders pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the orders pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the orders pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the orders pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the orders pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the orders pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the orders pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the orders pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the orders pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the orders pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the orders pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the orders pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the orders pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the orders pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the orders pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the orders pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the orders pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the orders pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the orders pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the orders pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The payments client.
pub mod payments {
    /// How many times a failed payments call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the payments pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the payments pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the payments pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the payments pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the payments pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the payments pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the payments pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the payments pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the payments pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the payments pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the payments pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the payments pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the payments pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the payments pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the payments pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the payments pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the payments pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the payments pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the payments pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the payments pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The profiles client.
pub mod profiles {
    /// How many times a failed profiles call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the profiles pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the profiles pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the profiles pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the profiles pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the profiles pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the profiles pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the profiles pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the profiles pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the profiles pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the profiles pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the profiles pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the profiles pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the profiles pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the profiles pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the profiles pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the profiles pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the profiles pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the profiles pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the profiles pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the profiles pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The reports client.
pub mod reports {
    /// How many times a failed reports call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the reports pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the reports pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the reports pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the reports pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the reports pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the reports pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the reports pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the reports pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the reports pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the reports pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the reports pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the reports pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the reports pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the reports pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the reports pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the reports pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the reports pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the reports pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the reports pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the reports pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The search client.
pub mod search {
    /// How many times a failed search call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the search pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the search pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the search pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the search pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the search pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the search pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the search pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the search pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the search pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the search pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the search pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the search pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the search pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the search pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the search pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the search pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the search pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the search pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the search pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the search pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The shipping client.
pub mod shipping {
    /// How many times a failed shipping call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the shipping pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the shipping pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the shipping pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the shipping pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the shipping pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the shipping pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the shipping pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the shipping pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the shipping pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the shipping pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the shipping pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the shipping pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the shipping pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the shipping pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the shipping pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the shipping pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the shipping pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the shipping pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the shipping pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the shipping pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}

/// The tickets client.
pub mod tickets {
    /// How many times a failed tickets call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {
        for attempt in 0..=MAX_RETRIES {
            if op(attempt) {
                return Some(attempt + 1);
            }
        }
        None
    }

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {
        if n > MAX_RETRIES {
            return 0;
        }
        100 * 2u64.pow(n)
    }

    /// Step 1 of the tickets pipeline: doubles and offsets its input.
    pub fn step_1(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(1)
    }

    /// Step 2 of the tickets pipeline: doubles and offsets its input.
    pub fn step_2(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(2)
    }

    /// Step 3 of the tickets pipeline: doubles and offsets its input.
    pub fn step_3(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(3)
    }

    /// Step 4 of the tickets pipeline: doubles and offsets its input.
    pub fn step_4(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(4)
    }

    /// Step 5 of the tickets pipeline: doubles and offsets its input.
    pub fn step_5(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(5)
    }

    /// Step 6 of the tickets pipeline: doubles and offsets its input.
    pub fn step_6(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(6)
    }

    /// Step 7 of the tickets pipeline: doubles and offsets its input.
    pub fn step_7(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(7)
    }

    /// Step 8 of the tickets pipeline: doubles and offsets its input.
    pub fn step_8(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(8)
    }

    /// Step 9 of the tickets pipeline: doubles and offsets its input.
    pub fn step_9(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(9)
    }

    /// Step 10 of the tickets pipeline: doubles and offsets its input.
    pub fn step_10(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(10)
    }

    /// Step 11 of the tickets pipeline: doubles and offsets its input.
    pub fn step_11(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(11)
    }

    /// Step 12 of the tickets pipeline: doubles and offsets its input.
    pub fn step_12(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(12)
    }

    /// Step 13 of the tickets pipeline: doubles and offsets its input.
    pub fn step_13(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(13)
    }

    /// Step 14 of the tickets pipeline: doubles and offsets its input.
    pub fn step_14(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(14)
    }

    /// Step 15 of the tickets pipeline: doubles and offsets its input.
    pub fn step_15(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(15)
    }

    /// Step 16 of the tickets pipeline: doubles and offsets its input.
    pub fn step_16(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(16)
    }

    /// Step 17 of the tickets pipeline: doubles and offsets its input.
    pub fn step_17(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(17)
    }

    /// Step 18 of the tickets pipeline: doubles and offsets its input.
    pub fn step_18(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(18)
    }

    /// Step 19 of the tickets pipeline: doubles and offsets its input.
    pub fn step_19(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(19)
    }

    /// Step 20 of the tickets pipeline: doubles and offsets its input.
    pub fn step_20(value: u64) -> u64 {
        value.wrapping_mul(2).wrapping_add(20)
    }
}
