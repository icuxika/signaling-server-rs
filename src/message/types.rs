use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum MessageType {
    AfterConnectionEstablished = 0,
    UpdateOnlineUser = 1,
    SendLocalDescription = 11,
    ReceiveLocalDescription = 12,
    SendCandidate = 13,
}

impl MessageType {
    pub fn code(&self) -> i32 {
        *self as i32
    }
}

impl TryFrom<i32> for MessageType {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(MessageType::AfterConnectionEstablished),
            1 => Ok(MessageType::UpdateOnlineUser),
            11 => Ok(MessageType::SendLocalDescription),
            12 => Ok(MessageType::ReceiveLocalDescription),
            13 => Ok(MessageType::SendCandidate),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    #[serde(rename = "senderId")]
    pub sender_id: u64,
    #[serde(rename = "receiverId")]
    pub receiver_id: u64,
    pub content: String,
    #[serde(rename = "type")]
    pub msg_type: i32,
}

impl Message {
    pub fn new(sender_id: u64, receiver_id: u64, content: String, msg_type: MessageType) -> Self {
        Self {
            sender_id,
            receiver_id,
            content,
            msg_type: msg_type.code(),
        }
    }
}
