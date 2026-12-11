mod contact_query;
mod new_contact;
mod update_contact;

pub use contact_query::ContactQuery;
pub use new_contact::NewContact;
pub use update_contact::UpdateContact;

use crate::{SalakError, SalakResult};

pub(crate) fn normalize_name(name: &str) -> SalakResult<String> {
    let name = name.trim().to_owned();
    if name.is_empty() || name.len() > 255 {
        return Err(SalakError::InvalidName { name });
    }
    Ok(name)
}

pub(crate) fn normalize_email(email: Option<&str>) -> SalakResult<Option<String>> {
    let Some(email) = email else {
        return Ok(None);
    };

    let email = email.trim().to_ascii_lowercase();
    if email.is_empty() {
        return Ok(None);
    }

    if email.len() > 255 || email.chars().any(char::is_whitespace) {
        return Err(SalakError::InvalidEmail { email });
    }

    let mut parts = email.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();

    if local.is_empty() || domain.is_empty() || parts.next().is_some() || !domain.contains('.') {
        return Err(SalakError::InvalidEmail { email });
    }

    if domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return Err(SalakError::InvalidEmail { email });
    }

    Ok(Some(email))
}

pub(crate) fn normalize_text(field: &'static str, value: Option<&str>) -> SalakResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };

    let value = value.trim().to_owned();
    if value.is_empty() {
        return Ok(None);
    }

    if value.len() > 255 {
        return Err(SalakError::TooLong {
            field,
            length: value.len(),
        });
    }

    Ok(Some(value))
}
