use crate::error::SalakResult;
use crate::models::{Contact, ContactKind};
use crate::support::ContactQuery;

use super::Contacts;

impl Contacts {
    /// Lists contacts of one kind, ordered by display name.
    pub async fn by_kind(&self, kind: ContactKind, filter: ContactQuery) -> SalakResult<Vec<Contact>> {
        let mut query = Contact::query().filter(Contact::kind.eq(kind));

        if let Some(active) = filter.active {
            query = query.filter(Contact::active.eq(active));
        }

        if let Some(limit) = filter.limit {
            query = query.limit(limit);
        }

        Ok(query.order_by(Contact::display_name).get().await?)
    }
}
