pub mod wire;

pub use wire::{
    DecodeError, Event, FrameReader, read_event, try_decode_event, write_event, EDGE_BOTTOM,
    EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, EDGE_UNSPECIFIED,
};
