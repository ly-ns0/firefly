use std::path::PathBuf;

use crate::{global::message::Message, queue::message::QueueMessage};

pub fn handle_paste_event(text: String) -> Option<Message> {
    match PathBuf::try_from(text) {
        Ok(pb) => return Some(Message::Queue(QueueMessage::QueuePaths(vec![pb]))),
        Err(_) => return None,
    }
}
