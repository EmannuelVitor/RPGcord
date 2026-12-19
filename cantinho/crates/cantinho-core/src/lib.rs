//! Núcleo do Cantinho do RPG da Yoru: regras sem disco, rede, relógio ou sorteio próprios.
#![forbid(unsafe_code)]

pub mod authority;
pub mod bestiary;
#[cfg(test)]
mod chat_tests;
pub mod command;
pub mod dice;
pub mod env;
pub mod error;
pub mod id;
pub mod initiative;
pub mod map;
#[cfg(test)]
mod map_tests;
#[cfg(test)]
mod move_member_tests;
pub mod note;
#[cfg(test)]
mod phase2_tests;
pub mod pieces;
pub mod presets;
pub mod protocol;
pub mod replica;
pub mod sheet;
pub mod state;
pub mod text;
pub mod view;
