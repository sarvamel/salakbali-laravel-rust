use crate::ContactKind;

/// A `Result` whose error is [`SalakError`].
pub type SalakResult<T> = Result<T, SalakError>;

/// Why a contact operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum SalakError {
    /// A display name was empty or longer than 255 bytes.
    #[error("a display name must be 1 to 255 bytes, found `{name}`")]
    InvalidName {
        /// The rejected name.
        name: String,
    },
    /// An email address failed the lightweight shape check.
    #[error("`{email}` is not a valid email address")]
    InvalidEmail {
        /// The rejected address.
        email: String,
    },
    /// The email already belongs to a contact of the same kind.
    #[error("a {kind} contact already uses `{email}`")]
    DuplicateEmail {
        /// The contact kind.
        kind: String,
        /// The duplicate address.
        email: String,
    },
    /// A phone number, tax ID, or external reference was longer than 255 bytes.
    #[error("{field} can be at most 255 bytes, found {length}")]
    TooLong {
        /// The field name.
        field: &'static str,
        /// The observed length.
        length: usize,
    },
    /// No contact has this ID.
    #[error("contact {0} does not exist")]
    NotFound(i64),
    /// The framework failed.
    #[error("the contact store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for SalakError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

impl SalakError {
    /// Formats a contact kind for an error message.
    pub(crate) fn kind_label(kind: ContactKind) -> String {
        kind.as_str().to_owned()
    }
}
