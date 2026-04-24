use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")] 
pub enum Message {
    Identify { id: Uuid, role: String }, 
    Register { id: Uuid },
    MouseClick { x: u32, y: u32 },
    
    // Ajoute cette ligne ici :
    StreamFrame { b64: String },

    // Le reste de ton code ne change pas...
    RequestConnection { target_id: Uuid }, 
    Offer { target_id: Uuid, sdp: String },
    Answer { target_id: Uuid, sdp: String },
    IceCandidate { 
        target_id: Uuid, 
        candidate: String, 
        sdp_mid: Option<String>, 
        sdp_mline_index: Option<u16> 
    },
    ControlInput { 
        mouse_x: f32, 
        mouse_y: f32, 
        button: Option<MouseButton>, 
        key: Option<String> 
    },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum MouseButton {
    Left, Right, Middle,
}