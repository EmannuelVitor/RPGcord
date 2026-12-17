//! A mesa pelo Supabase Realtime: canais privados que carregam os bytes já cifrados.

mod conn;
#[cfg(test)]
mod conn_tests;
pub(crate) mod meet;
#[cfg(test)]
mod meet_tests;
pub(crate) mod socket;
