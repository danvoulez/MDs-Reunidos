/// Common types and utilities for macOS remote observability
///
/// This crate provides shared types, protobuf definitions, and utilities
/// used by both the macOS agent and the central server.

pub mod proto {
    //! Generated protobuf types for gRPC communication
    tonic::include_proto!("macos_remote");
}

pub mod config;
pub mod error;
pub mod types;

pub use error::{Error, Result};
