//! Core traits and types for `download-manager-rs`.
//!
//! This crate provides the foundational abstractions that all other
//! `download-manager-*` crates depend on. It is `no_std` compatible
//! when the `std` feature is disabled (requires `alloc`).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod traits;
pub mod types;
pub mod strategy;
