use casino_core::prelude::*;
use casino_candles::CasinoDF;
use casino_polygon::DailyAggregate;
use crate::error::BridgeError;
use crate::bridge::core::{DataBridge, BridgeProvider, BridgeMetadata};
use std::collections::HashMap;

/// DataFrame to DataFrame bridge (pass-through with optional transformations)
pub struct DataFrameBridge {
    transforms: Vec<Box<dyn DataFrameTransform>>,
}

impl DataFrameBridge {
    pub fn new() -> Self {
        Self {
            transforms: Vec::new(),
        }
    }

    pub fn with_transform<T>(mut self, transform: T) -> Self 
    where 
        T: DataFrameTransform + 'static 
    {
        self.transforms.push(Box::new(transform));
        self
    }
}

impl DataBridge for DataFrameBridge {
    type Input = DataFrame;
    type Output = DataFrame;
    type Config = BridgeConfig;

    fn bridge(&self, mut input: Self::Input, config: &Self::Config) -> Result<Self::Output, BridgeError> {
        use casino_core::{debug_feature, verbose_feature};
        
        debug_feature!("Bridging DataFrame with {} transforms", self.transforms.len());
        
        if config.validation_enabled {
            self.validate_input(&input)?;
        }

        // Apply transforms in sequence
        for transform in &self.transforms {
            verbose_feature!("Applying transform: {}", transform.name());
            input = transform.transform(input)?;
        }

        verbose_feature!("DataFrame bridge complete: {} rows, {} columns", input.height(), input.width());
        Ok(input)
    }

    fn validate_input(&self, input: &Self::Input) -> Result<(), BridgeError> {
        if input.is_empty() {
            return Err(BridgeError::ValidationError("DataFrame is empty".to_string()));
        }
        Ok(())
    }

    fn supported_inputs(&self) -> Vec<String> {
        vec!["dataframe".to_string(), "polars".to_string()]
    }

    fn supported_outputs(&self) -> Vec<String> {
        vec!["dataframe".to_string(), "polars".to_string()]
    }
}

impl BridgeProvider for DataFrameBridge {
    fn create_bridge(&self) -> Box<dyn std::any::Any> {
        Box::new(DataFrameBridge::new())
    }

    fn metadata(&self) -> BridgeMetadata {
        BridgeMetadata {
            name: "DataFrameBridge".to_string(),
            version: "1.0.0".to_string(),
            description: "Bridge for DataFrame transformations".to_string(),
            supported_formats: vec!["dataframe".to_string(), "polars".to_string()],
        }
    }
}

/// DataFrame transform trait
pub trait DataFrameTransform {
    fn transform(&self, df: DataFrame) -> Result<DataFrame, BridgeError>;
    fn name(&self) -> String;
}

/// Candle data bridge
pub struct CandleBridge;

impl CandleBridge {
    pub fn new() -> Self {
        Self
    }
}

impl DataBridge for CandleBridge {
    type Input = DataFrame;
    type Output = CasinoDF;
    type Config = BridgeConfig;

    fn bridge(&self, input: Self::Input, config: &Self::Config) -> Result<Self::Output, BridgeError> {
        use casino_core::debug_feature;
        
        debug_feature!("Converting DataFrame to CasinoDF");
        
        if config.validation_enabled {
            self.validate_input(&input)?;
        }

        CasinoDF::new(input).map_err(|e| BridgeError::ConversionError(format!("Failed to create CasinoDF: {}", e)))
    }

    fn validate_input(&self, input: &Self::Input) -> Result<(), BridgeError> {
        let required_columns = ["o", "h", "l", "c", "v"];
        let column_names = input.get_column_names();
        
        for col in &required_columns {
            if !column_names.contains(col) {
                return Err(BridgeError::ValidationError(
                    format!("Missing required OHLCV column: {}", col)
                ));
            }
        }
        
        Ok(())
    }

    fn supported_inputs(&self) -> Vec<String> {
        vec!["dataframe".to_string(), "ohlcv".to_string()]
    }

    fn supported_outputs(&self) -> Vec<String> {
        vec!["casino_df".to_string(), "candles".to_string()]
    }
}

impl BridgeProvider for CandleBridge {
    fn create_bridge(&self) -> Box<dyn std::any::Any> {
        Box::new(CandleBridge::new())
    }

    fn metadata(&self) -> BridgeMetadata {
        BridgeMetadata {
            name: "CandleBridge".to_string(),
            version: "1.0.0".to_string(),
            description: "Bridge for converting DataFrames to CasinoDF".to_string(),
            supported_formats: vec!["dataframe".to_string(), "casino_df".to_string()],
        }
    }
}

/// Polygon data bridge
pub struct PolygonBridge;

impl PolygonBridge {
    pub fn new() -> Self {
        Self
    }
}

impl DataBridge for PolygonBridge {
    type Input = Vec<DailyAggregate>;
    type Output = DataFrame;
    type Config = BridgeConfig;

    fn bridge(&self, input: Self::Input, config: &Self::Config) -> Result<Self::Output, BridgeError> {
        use casino_core::debug_feature;
        
        debug_feature!("Converting {} DailyAggregates to DataFrame", input.len());
        
        if config.validation_enabled {
            self.validate_input(&input)?;
        }

        let df = DailyAggregate::collect_array(&input);
        Ok(df)
    }

    fn validate_input(&self, input: &Self::Input) -> Result<(), BridgeError> {
        if input.is_empty() {
            return Err(BridgeError::ValidationError("No daily aggregates provided".to_string()));
        }
        Ok(())
    }

    fn supported_inputs(&self) -> Vec<String> {
        vec!["daily_aggregates".to_string(), "polygon".to_string()]
    }

    fn supported_outputs(&self) -> Vec<String> {
        vec!["dataframe".to_string()]
    }
}

impl BridgeProvider for PolygonBridge {
    fn create_bridge(&self) -> Box<dyn std::any::Any> {
        Box::new(PolygonBridge::new())
    }

    fn metadata(&self) -> BridgeMetadata {
        BridgeMetadata {
            name: "PolygonBridge".to_string(),
            version: "1.0.0".to_string(),
            description: "Bridge for converting Polygon data to DataFrames".to_string(),
            supported_formats: vec!["polygon".to_string(), "dataframe".to_string()],
        }
    }
}

// Re-export for convenience
pub use crate::bridge::core::BridgeConfig;