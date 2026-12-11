/// Filters for listing contacts of one kind.
#[derive(Clone, Debug, Default)]
pub struct ContactQuery {
    /// Keep only active or only inactive contacts.
    pub active: Option<bool>,
    /// Return at most this many contacts.
    pub limit: Option<u64>,
}

impl ContactQuery {
    /// A query that returns every contact of the kind.
    pub fn new() -> Self {
        Self::default()
    }

    /// Keep only contacts with this active flag.
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Return at most `limit` contacts.
    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }
}
