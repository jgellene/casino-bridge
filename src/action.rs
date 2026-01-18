
use polars::prelude::*;
use casino_core::{DatasetFactory, DatasetFactoryDefault};
use casino_storage::parquet::{ParquetReader, ParquetWriter};
use casino_polygon::prelude::*;
use casino_analytics::prelude::*;
use crate::error::{CBError, CBResult};

/// Standard dataset types enumeration
#[derive(Debug, Clone, PartialEq)]
pub enum StdDatasetType {
    /// Represents all statistics dataset.
    AllStats,
    /// Represents time series dataset.
    TimeSeries,
    /// Represents full tickers dataset.
    FullTickers,
    /// Represents listed tickers dataset.
    ListedTickers,
    /// Represents exchanges dataset.
    Exchanges,
    /// Represents locales dataset.
    Locales,
    /// Represents ticker types dataset.
    TickerTypes,
    /// Represents markets dataset.
    Markets,
    /// Represents miscellaneous dataset.
    Misc,
    /// Represents base aggregate data dataset.
    BaseAggregateData,
    /// Represents top dollar aggregate data dataset.
    TopDollarAggregateData,
    /// Represents top dollar recent aggregate data dataset.
    TopDollarRecentAggregateData,
    /// Represents SPY dataset.
    Spy,
    /// Represents a single ticker dataset.
    SingleTicker(String),
    /// Represents daily aggregate dataset.
    DailyAggregate,
    /// Represents volatility table dataset.
    VolatilityTable,
    /// Represents extended volatility table dataset.
    VolatilityTableEx,
    /// Represents correlation table for top dollar dataset.
    CorrelationTableTopDollar,
    /// Represents correlation table for opportunities dataset.
    CorrelationTableOpportunities,
    /// Represents overnight aggregate dataset.
    OvernightAggregate,
}


impl StdDatasetType {
    /// Dispatches to a DatasetAction object.
    pub fn to_action(&self) -> Box<dyn DatasetAction> {
        match self {
            StdDatasetType::AllStats => Box::new(AllStatsAction),
            StdDatasetType::TimeSeries => Box::new(TimeSeriesAction),
            StdDatasetType::FullTickers => Box::new(FullTickersAction),
            StdDatasetType::ListedTickers => Box::new(ListedTickersAction),
            StdDatasetType::Exchanges => Box::new(ExchangeAction),
            StdDatasetType::Locales => Box::new(LocaleAction),
            StdDatasetType::TickerTypes => Box::new(TickerTypeAction),
            StdDatasetType::Markets => Box::new(MarketAction),
            StdDatasetType::Misc => Box::new(MiscAction),
            StdDatasetType::BaseAggregateData => {
                Box::new(BaseAggregateDataAction)
            }
            StdDatasetType::TopDollarAggregateData => {
                Box::new(TopDollarAggregateDataAction)
            }
            StdDatasetType::TopDollarRecentAggregateData => {
                Box::new(TopDollarRecentAggregateDataAction)
            }
            StdDatasetType::Spy => Box::new(SpyAction),
            StdDatasetType::SingleTicker(ticker) => {
                // For SingleTicker, we can return a specialized action if needed.
                // Here, we just return a FullTickersAction as a placeholder.
                eprintln!("Creating action for single ticker: {}", ticker);
                Box::new(SingleTickerDataAction(ticker.clone()))
            }   
            StdDatasetType::DailyAggregate => Box::new(DailyAggregateAction),
            StdDatasetType::VolatilityTable => Box::new(VolatilityTableAction),
            StdDatasetType::VolatilityTableEx => {
                Box::new(VolatilityTableExAction)
            }
            StdDatasetType::CorrelationTableTopDollar => {
                Box::new(CorrelationTableTopDollarAction)
            }
            StdDatasetType::CorrelationTableOpportunities => {
                Box::new(CorrelationTableOpportunitiesAction)
            }
            StdDatasetType::OvernightAggregate => {
                Box::new(OvernightAggregateAction)
            }
        }
    }
}
    /// Converts action tag to dataset type (internal helper function).

/// Converts action tag to dataset type (internal helper function).
#[allow(dead_code)]
fn to_dataset_action_opt(action_tag: &str) -> Option<StdDatasetType> {
    to_dataset_action_opt_tag(action_tag, None)
}

/// Converts action tag and optional ticker to dataset type.
fn to_dataset_action_opt_tag(action_tag: &str, ticker: Option<&str>) -> Option<StdDatasetType> {
    match action_tag {
        "all_stats" => Some(StdDatasetType::AllStats),
        "time_series" => Some(StdDatasetType::TimeSeries),
        "full_tickers" => Some(StdDatasetType::FullTickers),
        "listed_tickers" => Some(StdDatasetType::ListedTickers),
        "exchanges" => Some(StdDatasetType::Exchanges),
        "locales" => Some(StdDatasetType::Locales),
        "ticker_types" => Some(StdDatasetType::TickerTypes),
        "markets" => Some(StdDatasetType::Markets),
        "misc" => Some(StdDatasetType::Misc),
        "base_aggs" => Some(StdDatasetType::BaseAggregateData),
        "top_dollar_aggs" => Some(StdDatasetType::TopDollarAggregateData),
        "spy" => Some(StdDatasetType::Spy),
        "single_ticker" => {
            if let Some(t) = ticker {
                Some(StdDatasetType::SingleTicker(t.to_string()))
            } else {
                None
            }
        }   
        "daily_agg" => Some(StdDatasetType::DailyAggregate),
        "vol" => Some(StdDatasetType::VolatilityTable),
        "volex" => Some(StdDatasetType::VolatilityTableEx),
        "correlation_td" => Some(StdDatasetType::CorrelationTableTopDollar),
        "correlation_opps" => {
            Some(StdDatasetType::CorrelationTableOpportunities)
        }
        "overnight_agg" => Some(StdDatasetType::OvernightAggregate),
        _ => None,
    }
}

/// Converts a dataset tag string to a corresponding `DatasetAction` object, or returns an error if the tag is invalid.
pub fn to_dataset_action(tag: &str) -> CBResult<Box<dyn DatasetAction>> {
    match to_dataset_action_opt(tag) {
        Some(ds_type) => Ok(ds_type.to_action()),
        None => Err(CBError::new(&format!(
            "Invalid dataset type provided: {}",
            tag
        ))),
    }
}

/// Trait for dataset actions, providing methods to create, save, and load datasets.
///
/// Implement this trait for each dataset type to provide custom logic for creation, saving, and loading.
pub trait DatasetAction {
    /// Returns the name of the dataset action.
    fn name(&self) -> &'static str;
    /// Creates a new dataset and saves it to a parquet file.
    fn create_and_save(&self) -> CBResult<DataFrame> {
        Err(CBError::InvalidOperation(
            format!(
                "Creation of dataset {} is not implemented.",
                self.name()
            )
        ))
    }
    /// Loads a `DataFrame` from an existing parquet file.
    fn load_from_file(&self) -> CBResult<DataFrame> {
         Err(CBError::InvalidOperation(
            format!(
                "Loading of dataset {} is not implemented.",
                self.name()
            )
        ))
    }

    /// Get any associated `DatasetFactory' associated with the action.
    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        None
    }
}
/// Represents the action for the TimeSeries dataset.
#[derive(Debug, Clone, Copy)]
pub struct TimeSeriesAction;
impl DatasetAction for TimeSeriesAction {
    fn name(&self) -> &'static str {
        "TimeSeries"
    }
    /*
    fn create_and_save(&self) -> Result<DataFrame, Box<dyn std::error::Error>> {
        // TODO: Implement TimeSeries dataset creation
        Ok(DataFrame::default())
    }
    

    fn load_from_file(&self) -> Result<DataFrame, Box<dyn std::error::Error>> {
        // TODO: Implement TimeSeries dataset loading
        Ok(DataFrame::default())
    }
    */
}

/// Represents the action for the AllStats dataset.
#[derive(Debug, Clone, Copy)]
pub struct AllStatsAction;
impl DatasetAction for AllStatsAction {
    fn name(&self) -> &'static str {
        "AllStats"
    }
    /*
    fn create_and_save(&self) -> Result<DataFrame, Box<dyn std::error::Error>> {
        // TODO: Implement AllStats dataset creation
        Ok(DataFrame::default())
    }

    fn load_from_file(&self) -> Result<DataFrame, Box<dyn std::error::Error>> {
        // TODO: Implement AllStats dataset loading
        Ok(DataFrame::default())
    }
    */
}

/// Represents the action for the FullTickers dataset.
#[derive(Debug, Clone, Copy)]
pub struct FullTickersAction;
impl DatasetAction for FullTickersAction {
    fn name(&self) -> &'static str {
        "FullTickers"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        FullTickers::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        FullTickers::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(FullTickers::default()))
    }
}

/// Represents the action for the ListedTickers dataset.
#[derive(Debug, Clone, Copy)]
pub struct ListedTickersAction;
impl DatasetAction for ListedTickersAction {
    fn name(&self) -> &'static str {
        "ListedTickers"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        ListedTickers::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        ListedTickers::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(ListedTickers::default()))
    }
}

/// Represents the action for the Exchange dataset.
#[derive(Debug, Clone, Copy)]
pub struct ExchangeAction;
impl DatasetAction for ExchangeAction {
    fn name(&self) -> &'static str {
        "Exchange"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        Exchange::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        Exchange::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(Exchange::default()))
    }

}

/// Represents the action for the Locale dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct LocaleAction;
impl DatasetAction for LocaleAction {
    fn name(&self) -> &'static str {
        "Locale"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        Locale::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        Locale::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(Locale::default()))
    }

}
/*
macro_rules! defaultdataset_action_struct {
    ($name:ident) => {
        #[derive(Debug, Clone)]
        pub struct $name;
        impl DatasetAction for $name {
            fn name(&self) -> &str {
                stringify!($name)
            }
            fn create_and_save(&self) -> CBResult<DataFrame> {
                $name::default_create().map_err(|e| e.into())
            }
            fn load_from_file(&self) -> CBResult<DataFrame> {
                $name::default_read().map_err(|e| e.into())
            }
        }
    };
}*/

// Usage:
// dataset_action_struct!(TickerTypeAction);

/// Represents the action for the Market dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct MarketAction;
impl DatasetAction for MarketAction {
    fn name(&self) -> &'static str {
        "Market"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        Market::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        Market::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(Market::default()))
    }

}

/// Represents the action for the TickerType dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct TickerTypeAction;
impl DatasetAction for TickerTypeAction {
    fn name(&self) -> &'static str {
        "TickerType"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        TickerType::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        TickerType::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(TickerType::default()))
    }

}

/// Represents the action for the Misc dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct MiscAction;
impl DatasetAction for MiscAction {
    fn name(&self) -> &'static str {
        "Misc"
    }
    /*
    fn create_and_save(&self) -> Result<DataFrame, Box<dyn std::error::Error>> {
        // TODO: Implement Misc dataset creation
        Ok(DataFrame::default())
    }

    fn load_from_file(&self) -> Result<DataFrame, Box<dyn std::error::Error>> {
        // TODO: Implement Misc dataset loading
        Ok(DataFrame::default())
    }
    */

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        None
    }
}

/// Represents the action for the BaseAggregateData dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct BaseAggregateDataAction;
impl DatasetAction for BaseAggregateDataAction {
    fn name(&self) -> &'static str {
        "BaseAggregateData"
    }

    fn create_and_save(&self) -> CBResult<DataFrame> {
        let dataset = BaseAggregateData::default();
        dataset.create_and_save().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let dataset = BaseAggregateData::default();
        dataset.read_dataframe().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(BaseAggregateData::default()))
    }
}

/// Represents the action for the TopDollarAggregateData dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct TopDollarAggregateDataAction;
impl DatasetAction for TopDollarAggregateDataAction {
    fn name(&self) -> &'static str {
        "TopDollarAggregateData"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        let dataset = TopDollarAggregateData::default();
        dataset.create_and_save().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let dataset = TopDollarAggregateData::default();
        dataset.read_dataframe().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(TopDollarAggregateData::default()))
    }   
}
/// Represents the action for the TopDollarRecentAggregateData dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct TopDollarRecentAggregateDataAction;
impl DatasetAction for TopDollarRecentAggregateDataAction {
    fn name(&self) -> &'static str {
        "TopDollarRecentAggregateData"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        let dataset = TopDollarRecentAggregateData::default();
        dataset.create_and_save().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let dataset = TopDollarRecentAggregateData::default();
        dataset.read_dataframe().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(TopDollarRecentAggregateData::default()))
    }   
}

/// Represents the action for the SPY dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct SpyAction;
impl DatasetAction for SpyAction {
    fn name(&self) -> &'static str {
        "SPY"
    }

    fn create_and_save(&self) -> CBResult<DataFrame> {
        let dataset = SPYAggregateData::default();
        dataset.create_and_save().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let dataset = SPYAggregateData::default();
        dataset.read_dataframe().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(SPYAggregateData::default()))
    }
}

/// Represents the action for single ticker data.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct SingleTickerDataAction(String);
impl DatasetAction for SingleTickerDataAction {
    fn name(&self) -> &'static str {
        "SingleTicker"
    }

    fn create_and_save(&self) -> CBResult<DataFrame> {
        let dataset = SingleTickerFactory::new(&self.0);
        dataset.create_dataframe().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        Err(CBError::InvalidOperation(
            "Loading single ticker data from file is not supported.".into()
        ))
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(SingleTickerFactory::new(&self.0)))
    }

    // load_from_file() throws error because single ticker 
    // data is not stored separately.
}

/// Represents the action for the DailyAggregate dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct DailyAggregateAction;
impl DatasetAction for DailyAggregateAction {
    fn name(&self) -> &'static str {
        "DailyAggregate"
    }
        fn create_and_save(&self) -> CBResult<DataFrame> {
        DailyAggregate::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        DailyAggregate::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(DailyAggregate::default()))
    }
}

/// Represents the action for the VolatilityTable dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct VolatilityTableAction;
impl DatasetAction for VolatilityTableAction {
    fn name(&self) -> &'static str {
        "VolatilityTable"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        let factory = VolMetricsFactory::default();
        let df = factory.create_dataframe()
        .map_err(|e| {
            CBError::Other(format!(
                "Error creating volatility metrics dataframe: {e:?}"
            ))
        })?;
        let path = factory.parquet_file_path();
        ParquetWriter::new(df.clone()).write(&path)?;
        Ok(df)
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let factory = VolMetricsFactory::default();
        let parquet_path = factory.parquet_file_path();
        {
            use std::fs::File;
            let file = File::open(&parquet_path).map_err(|e| {
                CBError::InvalidOperation(
                    format!(
                        "Failed to open parquet file at {:?}: {}",
                        parquet_path, e
                    )
                    .into()
                )
            })?;
            ParquetReader::new(file)
                .and_then(|reader| reader.finish())
                .map_err(|e| {
                    PolarsError::InvalidOperation(
                        format!(
                            "Failed to read DataFrame at {:?}: {}",
                            parquet_path, e
                        )
                        .into(),
                    )
                    .into()
                })
        }
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(VolMetricsFactory::default()))
    }
}

/// Represents the action for the extended VolatilityTable dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct VolatilityTableExAction;
impl DatasetAction for VolatilityTableExAction {
    fn name(&self) -> &'static str {
        "VolatilityTableEx"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        let watchlist = casino_core::watchlist::Watchlist::TopDollar;
        let factory = VolMetricsFactoryEx::create(Some(&watchlist), 200);
        let df = factory.create_dataframe()
            .map_err(|e| {
            CBError::Other(format!(
                "Error creating volatility metrics dataframe: {e:?}"
            ))
        })?;
        let path = factory.parquet_file_path();
        ParquetWriter::new(df.clone()).write(&path)?;
        Ok(df)
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let watchlist = casino_core::watchlist::Watchlist::TopDollar;
        let factory = VolMetricsFactoryEx::create(Some(&watchlist), 200);
        let parquet_path = factory.parquet_file_path();
        {
            use std::fs::File;
            let file = File::open(&parquet_path).map_err(|e| {
                CBError::InvalidOperation(
                    format!(
                        "Failed to open parquet file at {:?}: {}",
                        parquet_path, e
                    )
                    .into()
                )
            })?;
            ParquetReader::new(file)
                .and_then(|reader| reader.finish())
                .map_err(|e| {
                    PolarsError::InvalidOperation(
                        format!(
                            "Failed to read DataFrame at {:?}: {}",
                            parquet_path, e
                        )
                        .into(),
                    )
                    .into()
                })
        }
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        let watchlist = casino_core::watchlist::Watchlist::TopDollar;
        let factory = VolMetricsFactoryEx::create(Some(&watchlist), 200);
        Some(Box::new(factory))
    }
}

/// Represents the action for the CorrelationTable TopDollar dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct CorrelationTableTopDollarAction;
impl DatasetAction for CorrelationTableTopDollarAction {
    fn name(&self) -> &'static str {
        "CorrelationTableTopDollar"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        let watchlist = casino_core::watchlist::Watchlist::TopDollar;
        let factory =
            CorrelationTableFactory::default_from_watchlist(&watchlist);
        factory.create_and_save().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let watchlist = casino_core::watchlist::Watchlist::TopDollar;
        let factory =
            CorrelationTableFactory::default_from_watchlist(&watchlist);
        factory.read_dataframe().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        let watchlist = casino_core::watchlist::Watchlist::TopDollar;
        let factory =
            CorrelationTableFactory::default_from_watchlist(&watchlist);
        Some(Box::new(factory))
    }
}

/// Represents the action for the `CorrelationTable` Opportunities dataset.
#[allow(missing_copy_implementations)]
#[derive(Debug, Clone)]
pub struct CorrelationTableOpportunitiesAction;
impl DatasetAction for CorrelationTableOpportunitiesAction {
    fn name(&self) -> &'static str {
        "CorrelationTableOpportunities"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        let watchlist = casino_core::watchlist::opportunities_watchlist();
        let factory =
            CorrelationTableFactory::default_from_watchlist(&watchlist);
        factory.create_and_save().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        let watchlist =casino_core::watchlist::opportunities_watchlist();
        let factory =
            CorrelationTableFactory::default_from_watchlist(&watchlist);
        factory.read_dataframe().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        let watchlist = casino_core::watchlist::opportunities_watchlist();
        let factory =
            CorrelationTableFactory::default_from_watchlist(&watchlist);
        Some(Box::new(factory))
    }
}

/// Represents the action for the OvernightAggregate dataset.
#[derive(Debug, Clone, Copy)]
pub struct OvernightAggregateAction;
impl DatasetAction for OvernightAggregateAction {
    fn name(&self) -> &'static str {
        "OvernightAggregate"
    }
    fn create_and_save(&self) -> CBResult<DataFrame> {
        OvernightAggregate::default_create().map_err(|e| e.into())
    }

    fn load_from_file(&self) -> CBResult<DataFrame> {
        OvernightAggregate::default_read().map_err(|e| e.into())
    }

    fn get_factory(&self) -> Option<Box<dyn DatasetFactory>> {
        Some(Box::new(OvernightAggregate::default()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bridge_to_dataset_action_opt_valid() {
        assert_eq!(
            to_dataset_action_opt("all_stats"),
            Some(StdDatasetType::AllStats)
        );
        assert_eq!(
            to_dataset_action_opt("time_series"),
            Some(StdDatasetType::TimeSeries)
        );
        assert_eq!(
            to_dataset_action_opt("full_tickers"),
            Some(StdDatasetType::FullTickers)
        );
        assert_eq!(
            to_dataset_action_opt("correlation_opps"),
            Some(StdDatasetType::CorrelationTableOpportunities)
        );
    }

    #[test]
    fn test_bridge_to_dataset_action_opt_invalid() {
        assert_eq!(to_dataset_action_opt("unknown_tag"), None);
        assert_eq!(to_dataset_action_opt(""), None);
    }

    #[test]
    fn test_bridge_to_dataset_action_valid() {
        let action = to_dataset_action("full_tickers").unwrap();
        assert_eq!(action.name(), "FullTickers");
    }

    #[test]
    fn test_bridge_to_dataset_action_invalid() {
        let result = to_dataset_action("not_a_real_tag");
        assert!(result.is_err());
    }

    #[test]
    fn test_bridge_dataset_action_name() {
        let actions: Vec<Box<dyn DatasetAction>> = vec![
            Box::new(AllStatsAction),
            Box::new(FullTickersAction),
            Box::new(ListedTickersAction),
            Box::new(ExchangeAction),
            Box::new(LocaleAction),
            Box::new(TickerTypeAction),
            Box::new(MarketAction),
            Box::new(MiscAction),
            Box::new(BaseAggregateDataAction),
            Box::new(TopDollarAggregateDataAction),
            Box::new(SpyAction),
            Box::new(DailyAggregateAction),
            Box::new(VolatilityTableAction),
            Box::new(VolatilityTableExAction),
            Box::new(CorrelationTableTopDollarAction),
            Box::new(CorrelationTableOpportunitiesAction),
            Box::new(OvernightAggregateAction),
        ];
        let names: Vec<&str> = actions.iter().map(|a| a.name()).collect();
        assert!(names.contains(&"FullTickers"));
        assert!(names.contains(&"AllStats"));
        assert!(names.contains(&"CorrelationTableOpportunities"));
    }

    #[test]
    fn test_bridge_default_create_and_save_not_implemented() {
        let action = AllStatsAction;
        let result = action.create_and_save();
        assert!(result.is_err());
        let err_str = format!("{}", result.unwrap_err());
        assert!(err_str.contains("not implemented"));
    }

    #[test]
    fn test_bridge_default_load_from_file_not_implemented() {
        let action = AllStatsAction;
        let result = action.load_from_file();
        assert!(result.is_err());
        let err_str = format!("{}", result.unwrap_err());
        assert!(err_str.contains("not implemented"));
    }

    #[test]
    #[ignore="Long running test with mutiple calls on long parquet files"]
    fn test_bridge_check_all_tags_load_from_file() {
        // List of all tags used in to_dataset_action_opt_tag()
        let mut report: String = String::new();
        let tags_and_tickers = vec![
            ("all_stats", None),
            ("time_series", None),
            ("full_tickers", None),
            ("listed_tickers", None),
            ("exchanges", None),
            ("locales", None),
            ("ticker_types", None),
            ("markets", None),
            ("misc", None),
            ("base_aggs", None),
            ("top_dollar_aggs", None),
            ("spy", None),
            ("single_ticker", Some("AAPL")),
            ("daily_agg", None),
            ("vol", None),
            ("volex", None),
            ("correlation_td", None),
            ("correlation_opps", None),
            ("overnight_agg", None),
        ];

        for (tag, ticker_opt) in tags_and_tickers {
            let ds_type_opt = if tag == "single_ticker" {
                to_dataset_action_opt_tag(tag, ticker_opt)
            } else {
                to_dataset_action_opt_tag(tag, None)
            };
            if let Some(ds_type) = ds_type_opt {
                let action = ds_type.to_action();
                let result = action.load_from_file();
                if result.is_err() {
                    eprintln!(
                        "DatasetAction {} (tag: {}) load_from_file error: {}\n",
                        action.name(),
                        tag,
                        result.as_ref().unwrap_err()
                    );
                    report.push_str(&format!(
                        "{}/{} - error: {}\n",
                        tag,
                        action.name(),
                        result.as_ref().unwrap_err()
                    ));
                } else {
                    let height = result.unwrap().height();
                    eprintln!(
                        "DatasetAction {} (tag: {}) load_from_file succeeded dataset contains {} records.\n",
                        action.name(),
                        tag,
                        &height
                    );
                    report.push_str(&format!(
                        "{}/{} - ok: {} records.\n",
                        tag,
                        action.name(),
                        &height
                    ));
                }
            } else {
                eprintln!(
                    "Tag '{}' did not produce a valid StdDatasetType (ticker: {:?})",
                    tag, ticker_opt
                );
                report.push_str(&format!(
                    "{}/None - no valid StdDatasetType\n", tag
                ));
            }
        }
        eprintln!("Report of tags not producing valid StdDatasetType:\n\n{}", report);
    }

    #[test]
    #[ignore="Long running test with mutiple calls on long parquet files"]
    fn test_bridge_check_all_actions_load_from_file() {
        // Directly instantiate each action and test load_from_file()
        let actions: Vec<Box<dyn DatasetAction>> = vec![
            Box::new(TimeSeriesAction),
            Box::new(AllStatsAction),
            Box::new(FullTickersAction),
            Box::new(ListedTickersAction),
            Box::new(ExchangeAction),
            Box::new(LocaleAction),
            Box::new(TickerTypeAction),
            Box::new(MarketAction),
            Box::new(MiscAction),
            Box::new(BaseAggregateDataAction),
            Box::new(TopDollarAggregateDataAction),
            Box::new(SpyAction),
            Box::new(DailyAggregateAction),
            Box::new(VolatilityTableAction),
            Box::new(VolatilityTableExAction),
            Box::new(CorrelationTableTopDollarAction),
            Box::new(CorrelationTableOpportunitiesAction),
            Box::new(OvernightAggregateAction),
        ];
        for action in actions {
            let result = action.load_from_file();
            if result.is_err() {
                eprintln!( "DatasetAction {} load_from_file failed: {}",
                    action.name(),
                    result.as_ref().unwrap_err()
                );
            } else {
                eprintln!(
                    "DatasetAction {} load_from_file succeeded dataset contains {} records.\n",
                    action.name(),
                    result.unwrap().height()
                );
            }
        }
    }
}
