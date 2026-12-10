use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};

use abw_files::{UnitDefLoaderError, UnitDefinition};

#[derive(Default, TypePath)]
pub struct UnitAssetLoader;

#[derive(Asset, TypePath, Deref)]
pub struct UnitDefAsset(UnitDefinition);

impl From<UnitDefinition> for UnitDefAsset {
    fn from(value: UnitDefinition) -> Self {
        Self(value)
    }
}

impl From<&UnitDefAsset> for UnitDefinition {
    fn from(value: &UnitDefAsset) -> Self {
        value.0.clone()
    }
}

impl AssetLoader for UnitAssetLoader {
    type Asset = UnitDefAsset;
    type Settings = ();
    type Error = UnitDefLoaderError;

    fn extensions(&self) -> &[&str] {
        &["abwu"]
    }

    fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        _load_context: &mut LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = std::result::Result<Self::Asset, Self::Error>>
    {
        Box::pin(async move {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes).await?;
            let content = std::str::from_utf8(&bytes)
                .map_err(|e| UnitDefLoaderError::ParseError(e.to_string()))?;

            UnitDefinition::parse(content).map(|data| data.into())
        })
    }
}
