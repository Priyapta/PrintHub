//! Adapter discovery, pembacaan atribut, dan pengiriman Print-Job PrintHub.

mod discovery;
mod ipp;
mod wifi;

pub use discovery::MdnsDiscovery;
pub use ipp::IppBackend;
pub use wifi::list_wifi;

mod wifi_session;
pub use wifi_session::{connect_wifi, disconnect_wifi};
