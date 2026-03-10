use anyhow::Result;
use async_trait::async_trait;

/// Trait so ShellTool can be tested without a real tty.
#[async_trait]
pub trait Confirm: Send + Sync {
    async fn ask(&self, message: &str) -> Result<bool>;
}

/// Test double: always returns a fixed answer.
pub struct AlwaysConfirm(pub bool);

#[async_trait]
impl Confirm for AlwaysConfirm {
    async fn ask(&self, _message: &str) -> Result<bool> {
        Ok(self.0)
    }
}

/// Production implementation: writes prompt to /dev/tty and reads y/N from it.
/// Using /dev/tty directly bypasses stdin/stdout pipes (like rm -i does).
pub struct TtyConfirm;

#[async_trait]
impl Confirm for TtyConfirm {
    async fn ask(&self, message: &str) -> Result<bool> {
        use std::fs::OpenOptions;
        use std::io::{Read, Write};

        let mut tty = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")?;

        write!(tty, "{} [y/N] ", message)?;
        tty.flush()?;

        let mut buf = [0u8; 1];
        tty.read_exact(&mut buf)?;
        let _ = tty.read(&mut [0u8; 256]);

        Ok(buf[0] == b'y' || buf[0] == b'Y')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn always_confirm_true_returns_true() {
        assert!(AlwaysConfirm(true).ask("test").await.unwrap());
    }

    #[tokio::test]
    async fn always_confirm_false_returns_false() {
        assert!(!AlwaysConfirm(false).ask("test").await.unwrap());
    }
}
