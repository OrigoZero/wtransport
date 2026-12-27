use crate::bytes::BytesWriter;
use crate::capsule::capsule_types;
use crate::capsule::Capsule;
use crate::capsule::CapsuleKind;
use crate::error::ErrorCode;
use crate::frame::Frame;
use crate::varint::VarInt;

/// Capsules for WebTransport session termination.
#[derive(Clone, Debug)]
pub struct CloseWebTransportSession {
    error_code: u32,
    reason: String,
}

impl CloseWebTransportSession {
    /// The longest reason the capsule carries, in bytes.
    pub const MAX_REASON_LEN: usize = 1024;

    /// A capsule stating `error_code` and `reason`.
    ///
    /// A `reason` longer than [`Self::MAX_REASON_LEN`] is cut at the last
    /// character that ends within it.
    pub fn new(error_code: u32, reason: &str) -> Self {
        let mut end = reason.len().min(Self::MAX_REASON_LEN);
        while !reason.is_char_boundary(end) {
            end -= 1;
        }

        Self {
            error_code,
            reason: reason[..end].to_string(),
        }
    }

    /// Generates the HTTP3 DATA [`Frame`] that carries this capsule on the
    /// session stream.
    pub fn generate_frame(&self) -> Frame<'static> {
        let value_len = 4 + self.reason.len() as u32;
        let mut payload = Vec::new();

        payload
            .put_varint(capsule_types::CAPSULE_TYPE_CLOSE_WEBTRANSPORT_SESSION)
            .expect("Vec does not have EndOfBuffer");
        payload
            .put_varint(VarInt::from_u32(value_len))
            .expect("Vec does not have EndOfBuffer");
        payload.extend_from_slice(&self.error_code.to_be_bytes());
        payload.extend_from_slice(self.reason.as_bytes());

        Frame::new_data(payload.into())
    }

    /// Parses from [`Capsule`].
    ///
    /// # Panics
    ///
    /// Panics if `capsule` is not
    /// [`CloseWebTransportSession`](CapsuleKind::CloseWebtransportsession) type.
    pub fn with_capsule(capsule: &Capsule) -> Result<Self, ErrorCode> {
        assert!(matches!(
            capsule.kind(),
            CapsuleKind::CloseWebTransportSession
        ));

        let payload = capsule.payload();

        if payload.len() < 4 || payload.len() > 4 + Self::MAX_REASON_LEN {
            return Err(ErrorCode::Datagram);
        }

        let error_code =
            u32::from_be_bytes(payload[..4].try_into().expect("4B to u32 should succeed"));
        let reason = std::str::from_utf8(&payload[4..])
            .map_err(|_| ErrorCode::Datagram)?
            .to_string();

        Ok(Self { error_code, reason })
    }

    /// Returns the error code sent over this capsule.
    pub fn error_code(&self) -> VarInt {
        VarInt::from_u32(self.error_code)
    }

    /// Returns the reason sent over this capsule.
    pub fn reason(&self) -> &str {
        &self.reason
    }
}
