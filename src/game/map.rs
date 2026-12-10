use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};

use abw_files::*;

#[derive(Asset, TypePath, Clone, Deref)]
pub struct Map(pub MapDefinition);

impl From<MapDefinition> for Map {
    fn from(value: MapDefinition) -> Self {
        Self(value)
    }
}

impl From<&Map> for Matrix<Terrain> {
    fn from(val: &Map) -> Self {
        val.terrain().clone()
    }
}

// Asset loader
#[derive(Default, TypePath)]
pub struct MapAssetLoader;

impl AssetLoader for MapAssetLoader {
    type Asset = Map;
    type Settings = ();
    type Error = MapLoaderError;

    fn extensions(&self) -> &[&str] {
        &["abwm"]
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
                .map_err(|e| MapLoaderError::ParseError(e.to_string()))?;
            bevy::log::info!("Map loaded {}", content);

            MapDefinition::parse(content).map(|map| map.into())
        })
    }
}
