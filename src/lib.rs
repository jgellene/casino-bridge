//! Casino bridge library providing core actions and error handling.
//! Only action and casino_bridge_error mods are exported.
/// Casino bridge library providing core actions and error handling.
pub mod action;
pub use action::*;


/// Error types for the casino bridge library.
pub mod error;
pub use error::CasinoBridgeError;

/*
//! Bridge and integration layer for casino crate ecosystem
//! Handles data transformation, format conversion, and system integration
pub mod action


pub mod bridge;
pub mod adapters;
pub mod connectors;
pub mod migration;
pub mod error;

pub use bridge::*;
pub use adapters::*;
pub use connectors::*;
pub use migration::*;
pub use error::*;

/// Re-export core functionality
pub use casino_core::prelude::*;
pub use casino_storage::prelude::*;
pub use casino_polygon::prelude::*;
pub use casino_candles::prelude::*;

/// Bridge-specific prelude
pub mod prelude {
    pub use crate::bridge::*;
    pub use crate::adapters::*;
    pub use crate::connectors::*;
    pub use crate::migration::*;
    pub use crate::error::*;
    pub use casino_core::prelude::*;
    pub use casino_storage::prelude::*;
    pub use casino_polygon::prelude::*;
    pub use casino_candles::prelude::*;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bridge_config_creation() {
        let config = BridgeConfig::new("source".to_string(), "target".to_string());
        assert_eq!(config.source_format, "source");
        assert_eq!(config.target_format, "target");
        assert!(config.validation_enabled);
    }

    #[test]
    fn test_bridge_registry_creation() {
        let registry = BridgeRegistry::with_defaults();
        let bridges = registry.list_bridges();
        assert!(!bridges.is_empty());
        assert!(bridges.contains(&"dataframe".to_string()));
    }

    #[test]
    fn test_dataframe_bridge() -> Result<(), BridgeError> {
        let df = df![
            "a" => [1, 2, 3],
            "b" => [4.0, 5.0, 6.0],
        ].unwrap();

        let bridge = DataFrameBridge::new();
        let config = BridgeConfig::default();
        let result = bridge.bridge(df, &config)?;
        
        assert_eq!(result.height(), 3);
        assert_eq!(result.width(), 2);
        Ok(())
    }

    #[test]
    fn test_migration_config_default() {
        let config = MigrationConfig::default();
        assert_eq!(config.batch_size, 10000);
        assert!(config.preserve_schema);
        assert!(config.validate_migration);
    }
}
    */