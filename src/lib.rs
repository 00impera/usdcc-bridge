use near_sdk::{env, near, near_bindgen};

#[near(contract_state)]
pub struct UsdccBridge {
    pub total_bridged: u128,
    pub bridge_count: u64,
}

impl Default for UsdccBridge {
    fn default() -> Self {
        Self { total_bridged: 0, bridge_count: 0 }
    }
}

#[near_bindgen]
impl UsdccBridge {
    #[init]
    pub fn new() -> Self { Self::default() }

    #[init(ignore_state)]
    pub fn migrate() -> Self { Self::default() }

    pub fn emit_bridge(&mut self, amount: String, monad_recipient: String) {
        let amt: u128 = amount.parse().unwrap_or(0);
        self.bridge_count += 1;
        self.total_bridged += amt;
        let mut log = String::new();
        log.push_str(&monad_recipient);
        log.push('|');
        log.push_str(&amount);
        log.push('|');
        log.push_str(&self.bridge_count.to_string());
        env::log_str(&log);
    }

    pub fn get_bridge_count(&self) -> u64 { self.bridge_count }
    pub fn get_total_bridged(&self) -> String { self.total_bridged.to_string() }
}
