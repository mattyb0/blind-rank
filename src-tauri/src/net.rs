//! Wire protocol between a host and its guests: one bidirectional QUIC stream per guest,
//! carrying length-prefixed JSON frames.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Protocol id. Bump the version on breaking changes so old and new apps refuse each other.
pub const ALPN: &[u8] = b"blind-rank/1";

/// Biggest frame we'll accept. Views are a few KB; this only guards against garbage.
pub const MAX_FRAME_BYTES: u32 = 1024 * 1024;

/// Guest to host.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum ToHost {
    /// First frame on a new connection.
    Hello { name: String },
    /// An engine `Action` as JSON. Parsed by the host.
    Act { action: serde_json::Value },
}

/// Host to guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum ToGuest {
    /// The guest's current `View` as JSON.
    View { view: serde_json::Value },
    /// An action of theirs was refused, or they couldn't join.
    Error { message: String },
    /// The host removed them.
    Kicked,
    /// The host closed the room.
    Closed,
}

pub async fn write_frame<W: AsyncWrite + Unpin, T: Serialize>(w: &mut W, msg: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(msg).map_err(|e| e.to_string())?;
    let len = u32::try_from(bytes.len()).ok().filter(|&n| n <= MAX_FRAME_BYTES).ok_or("frame too large")?;
    w.write_all(&len.to_be_bytes()).await.map_err(|e| e.to_string())?;
    w.write_all(&bytes).await.map_err(|e| e.to_string())?;
    w.flush().await.map_err(|e| e.to_string())
}

pub async fn read_frame<R: AsyncRead + Unpin, T: DeserializeOwned>(r: &mut R) -> Result<T, String> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len).await.map_err(|e| e.to_string())?;
    let len = u32::from_be_bytes(len);
    if len > MAX_FRAME_BYTES {
        return Err(format!("frame of {len} bytes is too large"));
    }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
    serde_json::from_slice(&buf).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn frames_round_trip() {
        let (mut a, mut b) = tokio::io::duplex(64 * 1024);
        write_frame(&mut a, &ToHost::Hello { name: "Sam".into() }).await.unwrap();
        write_frame(&mut a, &ToGuest::Kicked).await.unwrap();
        assert!(matches!(read_frame(&mut b).await.unwrap(), ToHost::Hello { name } if name == "Sam"));
        assert!(matches!(read_frame(&mut b).await.unwrap(), ToGuest::Kicked));
    }

    #[tokio::test]
    async fn oversized_frame_is_refused() {
        let (mut a, mut b) = tokio::io::duplex(64);
        a.write_all(&(MAX_FRAME_BYTES + 1).to_be_bytes()).await.unwrap();
        assert!(read_frame::<_, ToGuest>(&mut b).await.is_err());
    }
}
