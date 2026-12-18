use std::fmt::{self, Display, Formatter};

/// An XRPC call failure that keeps the server error name alongside the
/// rendered message, so callers can classify failures without parsing text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct XrpcError {
    name: Option<String>,
    message: String,
}

impl XrpcError {
    /// Convert an `atrium` XRPC error into a classified error.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "used directly as a map_err handler"
    )]
    pub(crate) fn from_atrium<E>(error: atrium_api::xrpc::Error<E>) -> Self
    where
        E: std::fmt::Debug + Display,
    {
        let message = error.to_string();
        let name = match &error {
            atrium_api::xrpc::Error::XrpcResponse(response) => match &response.error {
                Some(atrium_api::xrpc::error::XrpcErrorKind::Undefined(body)) => body.error.clone(),
                Some(atrium_api::xrpc::error::XrpcErrorKind::Custom(custom)) => custom
                    .to_string()
                    .split(':')
                    .next()
                    .map(str::trim)
                    .filter(|token| !token.is_empty())
                    .map(str::to_string),
                None => None,
            },
            _ => None,
        };
        Self { name, message }
    }

    #[cfg(test)]
    pub(crate) fn from_parts(name: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            name: name.map(str::to_string),
            message: message.into(),
        }
    }

    /// The XRPC error name reported by the server, when one was present.
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Whether this failure means the requested record does not exist.
    pub(crate) fn is_record_not_found(&self) -> bool {
        self.name() == Some("RecordNotFound") || self.message.contains("Could not locate record")
    }
}

impl Display for XrpcError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for XrpcError {}
