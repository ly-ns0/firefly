use std::path::PathBuf;

use crate::{global::message::Message, queue::message::QueueMessage};

pub fn handle_paste_event(text: String) -> Option<Message> {
    let pbs: Vec<PathBuf> = text
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    return Some(Message::Queue(QueueMessage::QueuePaths(pbs)));
}
