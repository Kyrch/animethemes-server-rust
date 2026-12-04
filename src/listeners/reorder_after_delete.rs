use laravel::{
    event::{Event, listener},
    model::Deleted,
};

use crate::{
    models::{content::SongStaff, list::Track, user::Favorite},
    traits::sortable::Sortable,
};

#[listener]
pub async fn reorder_tracks(event: Event<Deleted<Track>>) -> laravel::Result<()> {
    event.model.reorder_after_delete().await?;

    Ok(())
}

#[listener]
pub async fn reorder_favorites(event: Event<Deleted<Favorite>>) -> laravel::Result<()> {
    event.model.reorder_after_delete().await?;

    Ok(())
}

#[listener]
pub async fn reorder_song_staff(event: Event<Deleted<SongStaff>>) -> laravel::Result<()> {
    event.model.reorder_after_delete().await?;

    Ok(())
}
