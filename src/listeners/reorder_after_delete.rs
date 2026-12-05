use laravel::event::{Event, listener};
use laravel::model::Deleted;

use crate::models::content::SongStaff;
use crate::models::list::Track;
use crate::models::user::Favorite;
use crate::traits::sortable::Sortable;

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
