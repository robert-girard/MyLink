#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{mpsc, OnceLock},
    thread::{self, JoinHandle},
};

const QUEUE_CAPACITY: usize = 1024;
const MAX_BYTES: u64 = 10_000_000;
const ARCHIVES: u32 = 5;

enum Message {
    Line(Vec<u8>),
    Shutdown,
}

static QUEUE: OnceLock<mpsc::SyncSender<Message>> = OnceLock::new();

pub struct FileWriter(Option<JoinHandle<()>>);

pub fn start_file_logging() -> FileWriter {
    if std::env::var("MYLINK_LOG_FILES").is_ok_and(|v| v.eq_ignore_ascii_case("false")) {
        return FileWriter(None);
    }
    let (sender, receiver) = mpsc::sync_channel(QUEUE_CAPACITY);
    let worker = thread::Builder::new()
        .name("mylink-log-writer".into())
        .spawn(move || {
            if write_lines(receiver).is_err() {
                super::file_warning("file_unavailable");
            }
        });
    match worker {
        Ok(worker) => {
            let _ = QUEUE.set(sender);
            FileWriter(Some(worker))
        }
        Err(_) => {
            super::file_warning("file_unavailable");
            FileWriter(None)
        }
    }
}

pub(super) fn enqueue(line: Vec<u8>) {
    if let Some(queue) = QUEUE.get() {
        // A disconnected worker has already reported its failure on stdout.
        if let Err(mpsc::TrySendError::Full(_)) = queue.try_send(Message::Line(line)) {
            super::file_warning("queue_full");
        }
    }
}

impl Drop for FileWriter {
    fn drop(&mut self) {
        if let Some(worker) = self.0.take() {
            if let Some(queue) = QUEUE.get() {
                let _ = queue.send(Message::Shutdown);
            }
            let _ = worker.join();
        }
    }
}

fn write_lines(receiver: mpsc::Receiver<Message>) -> io::Result<()> {
    fs::create_dir_all("data/logs")?;
    let mut output = RotatingFile::open("data/logs/mylink.jsonl".into())?;
    while let Ok(Message::Line(record)) = receiver.recv() {
        output.write_record(&record)?;
    }
    Ok(())
}

struct RotatingFile {
    path: PathBuf,
    file: File,
    size: u64,
}

impl RotatingFile {
    fn open(path: PathBuf) -> io::Result<Self> {
        let file = open_log_file(&path)?;
        let size = file.metadata()?.len();
        Ok(Self { path, file, size })
    }

    fn write_record(&mut self, record: &[u8]) -> io::Result<()> {
        if self.size > 0 && self.size.saturating_add(record.len() as u64) > MAX_BYTES {
            self.rotate()?;
        }
        self.file.write_all(record)?;
        self.size += record.len() as u64;
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        // Move newest last. Renaming over the oldest archive bounds retention.
        for index in (1..ARCHIVES).rev() {
            let source = archive_path(&self.path, index);
            if source.try_exists()? {
                fs::rename(source, archive_path(&self.path, index + 1))?;
            }
        }
        fs::rename(&self.path, archive_path(&self.path, 1))?;
        self.file = open_log_file(&self.path)?;
        self.size = 0;
        Ok(())
    }
}

fn open_log_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    options.mode(0o600);
    options.open(path)
}

fn archive_path(base: &Path, index: u32) -> PathBuf {
    base.with_added_extension(index.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_existing_log_and_keeps_five_numbered_archives() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("mylink.jsonl");
        File::create(&path).unwrap().set_len(MAX_BYTES - 1).unwrap();
        for index in 1..=ARCHIVES {
            fs::write(archive_path(&path, index), format!("archive-{index}")).unwrap();
        }
        let mut output = RotatingFile::open(path.clone()).unwrap();

        output.write_record(b"new-line\n").unwrap();

        assert_eq!(
            fs::metadata(archive_path(&path, 1)).unwrap().len(),
            MAX_BYTES - 1
        );
        assert_eq!(fs::read(archive_path(&path, 2)).unwrap(), b"archive-1");
        assert_eq!(fs::read(archive_path(&path, 5)).unwrap(), b"archive-4");
        assert!(!archive_path(&path, 6).exists());
        assert_eq!(fs::read(&path).unwrap(), b"new-line\n");
    }
}
