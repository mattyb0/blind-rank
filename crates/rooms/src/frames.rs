//! Links over byte streams (an iroh QUIC stream, or anything `AsyncRead`/`AsyncWrite`):
//! each message is a `u32` big-endian length and then JSON.

use serde::{Serialize, de::DeserializeOwned};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use crate::config::MAX_MESSAGE_BYTES;

pub async fn write_frame<W: AsyncWrite + Unpin, T: Serialize>(w: &mut W, msg: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(msg).map_err(|e| e.to_string())?;
    let len = u32::try_from(bytes.len()).ok().filter(|&n| n <= MAX_MESSAGE_BYTES).ok_or("frame too large")?;
    w.write_all(&len.to_be_bytes()).await.map_err(|e| e.to_string())?;
    w.write_all(&bytes).await.map_err(|e| e.to_string())?;
    w.flush().await.map_err(|e| e.to_string())
}

pub async fn read_frame<R: AsyncRead + Unpin, T: DeserializeOwned>(r: &mut R) -> Result<T, String> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len).await.map_err(|e| e.to_string())?;
    let len = u32::from_be_bytes(len);
    if len > MAX_MESSAGE_BYTES {
        return Err(format!("frame of {len} bytes is too large"));
    }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
    serde_json::from_slice(&buf).map_err(|e| e.to_string())
}

/// Read frames into `tx` until the stream ends, breaks, or nobody listens.
pub fn spawn_reader<R, T>(mut r: R, tx: UnboundedSender<T>) -> JoinHandle<()>
where
    R: AsyncRead + Unpin + Send + 'static,
    T: DeserializeOwned + Send + 'static,
{
    tokio::spawn(async move {
        while let Ok(msg) = read_frame::<_, T>(&mut r).await {
            if tx.send(msg).is_err() {
                break;
            }
        }
    })
}

/// Write `rx` as frames until every sender is dropped, writing fails, or a message
/// `is_last`. Hands the writer back so the transport can finish the stream.
pub fn spawn_writer<W, T>(mut w: W, mut rx: UnboundedReceiver<T>, is_last: fn(&T) -> bool) -> JoinHandle<W>
where
    W: AsyncWrite + Unpin + Send + 'static,
    T: Serialize + Send + Sync + 'static,
{
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if write_frame(&mut w, &msg).await.is_err() || is_last(&msg) {
                break;
            }
        }
        w
    })
}
