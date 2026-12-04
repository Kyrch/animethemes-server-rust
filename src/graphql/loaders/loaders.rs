use std::time::Duration;

use async_graphql::dataloader::DataLoader;
use async_graphql::{EmptySubscription, SchemaBuilder};
use laravel::config;

use crate::config::graphql::GraphqlConfig;
use crate::graphql::loaders::auth::user::user_favorites::UserFavoritesLoader;
use crate::graphql::loaders::auth::user::user_playlists::UserPlaylistsLoader;
use crate::graphql::loaders::auth::user::user_ratings::UserRatingsLoader;
use crate::graphql::loaders::auth::user::user_roles::UserRolesLoader;
use crate::graphql::loaders::auth::user::user_watchhistory::UserWatchHistoryLoader;
use crate::graphql::loaders::content::anime::anime_images::AnimeImagesLoader;
use crate::graphql::loaders::content::anime::anime_resources::AnimeResourcesLoader;
use crate::graphql::loaders::content::anime::anime_series::AnimeSeriesLoader;
use crate::graphql::loaders::content::anime::anime_studios::AnimeStudiosLoader;
use crate::graphql::loaders::content::anime::anime_synonyms::AnimeSynonymsLoader;
use crate::graphql::loaders::content::anime::anime_themes::ThemesLoader;
use crate::graphql::loaders::content::artist::artist_groups::ArtistGroupsLoader;
use crate::graphql::loaders::content::artist::artist_images::ArtistImagesLoader;
use crate::graphql::loaders::content::artist::artist_members::ArtistMembersLoader;
use crate::graphql::loaders::content::artist::artist_membersongstaffs::ArtistMemberSongStaffsLoader;
use crate::graphql::loaders::content::artist::artist_resources::ArtistResourcesLoader;
use crate::graphql::loaders::content::artist::artist_songstaffs::ArtistSongStaffsLoader;
use crate::graphql::loaders::content::artist::artist_synonyms::ArtistSynonymsLoader;
use crate::graphql::loaders::content::artist::artist_themestaffs::ArtistThemeStaffsLoader;
use crate::graphql::loaders::content::entry::entry_videos::EntryVideosLoader;
use crate::graphql::loaders::content::global::anime::AnimeLoader;
use crate::graphql::loaders::content::global::artist::ArtistLoader;
use crate::graphql::loaders::content::global::audio::AudioLoader;
use crate::graphql::loaders::content::global::entry::EntryLoader;
use crate::graphql::loaders::content::global::page::PageLoader;
use crate::graphql::loaders::content::global::playlist::PlaylistLoader;
use crate::graphql::loaders::content::global::series::SeriesLoader;
use crate::graphql::loaders::content::global::song::SongLoader;
use crate::graphql::loaders::content::global::studio::StudioLoader;
use crate::graphql::loaders::content::global::theme::ThemeLoader;
use crate::graphql::loaders::content::global::themegroup::ThemeGroupLoader;
use crate::graphql::loaders::content::global::user::UserLoader;
use crate::graphql::loaders::content::global::video::VideoLoader;
use crate::graphql::loaders::content::series::series_anime::SeriesAnimeLoader;
use crate::graphql::loaders::content::song::song_resources::SongResourcesLoader;
use crate::graphql::loaders::content::song::song_staffs::SongStaffsLoader;
use crate::graphql::loaders::content::song::song_themes::SongThemesLoader;
use crate::graphql::loaders::content::studio::studio_anime::StudioAnimeLoader;
use crate::graphql::loaders::content::studio::studio_images::StudioImagesLoader;
use crate::graphql::loaders::content::studio::studio_resources::StudioResourcesLoader;
use crate::graphql::loaders::content::theme::theme_entries::ThemeEntriesLoader;
use crate::graphql::loaders::content::theme::theme_staffs::ThemeStaffsLoader;
use crate::graphql::loaders::content::video::video_entries::VideoThemeEntriesLoader;
use crate::graphql::loaders::content::video::video_script::VideoScriptLoader;
use crate::graphql::loaders::content::video::video_tracks::VideoTracksLoader;
use crate::graphql::loaders::list::playlist::playlist_tracks::PlaylistTracksLoader;
use crate::graphql::loaders::list::playlist::playlist_tracks_count::PlaylistTracksCountLoader;
use crate::graphql::mutation::Mutation;

fn loader<L>(loader: L) -> DataLoader<L>
where
    L: Send + Sync + 'static,
{
    let config = config::config();
    let config = config.section::<GraphqlConfig>();

    DataLoader::new(loader, laravel::task::spawn)
        .delay(Duration::from_millis(config.dataloader_delay_ms))
        .max_batch_size(config.dataloader_max_batch_size)
}

pub trait RegisterLoaders {
    fn register_loaders(self) -> Self;
}

impl<Query> RegisterLoaders for SchemaBuilder<Query, Mutation, EmptySubscription> {
    fn register_loaders(self) -> Self {
        self.data(loader(AnimeLoader {}))
            .data(loader(ArtistLoader {}))
            .data(loader(AudioLoader {}))
            .data(loader(EntryLoader {}))
            .data(loader(PageLoader {}))
            .data(loader(PlaylistLoader {}))
            .data(loader(SeriesLoader {}))
            .data(loader(SongLoader {}))
            .data(loader(StudioLoader {}))
            .data(loader(ThemeLoader {}))
            .data(loader(ThemeGroupLoader {}))
            .data(loader(UserLoader {}))
            .data(loader(VideoLoader {}))
            .data(loader(UserPlaylistsLoader {}))
            .data(loader(UserRatingsLoader {}))
            .data(loader(UserRolesLoader {}))
            .data(loader(UserWatchHistoryLoader {}))
            .data(loader(UserFavoritesLoader {}))
            .data(loader(AnimeSynonymsLoader {}))
            .data(loader(ThemesLoader {}))
            .data(loader(ThemeEntriesLoader {}))
            .data(loader(EntryVideosLoader {}))
            .data(loader(AnimeResourcesLoader {}))
            .data(loader(AnimeImagesLoader {}))
            .data(loader(AnimeSeriesLoader {}))
            .data(loader(AnimeStudiosLoader {}))
            .data(loader(ArtistSynonymsLoader {}))
            .data(loader(ArtistResourcesLoader {}))
            .data(loader(ArtistImagesLoader {}))
            .data(loader(ArtistGroupsLoader {}))
            .data(loader(ArtistMembersLoader {}))
            .data(loader(ArtistSongStaffsLoader {}))
            .data(loader(ArtistMemberSongStaffsLoader {}))
            .data(loader(ArtistThemeStaffsLoader {}))
            .data(loader(SeriesAnimeLoader {}))
            .data(loader(SongResourcesLoader {}))
            .data(loader(SongThemesLoader {}))
            .data(loader(SongStaffsLoader {}))
            .data(loader(StudioAnimeLoader {}))
            .data(loader(StudioResourcesLoader {}))
            .data(loader(StudioImagesLoader {}))
            .data(loader(ThemeStaffsLoader {}))
            .data(loader(VideoThemeEntriesLoader {}))
            .data(loader(VideoScriptLoader {}))
            .data(loader(VideoTracksLoader {}))
            .data(loader(PlaylistTracksLoader {}))
            .data(loader(PlaylistTracksCountLoader {}))
    }
}
