use std::future::{Future, IntoFuture};

use laravel::{
    db::{self, Builder, Condition},
    model::{Column, Model},
};

pub trait Sortable: Model<MassUpdate: IntoFuture<IntoFuture: Send>> {
    fn sort_query() -> Builder<Self>;

    fn order_column() -> Column<Self, i32>;

    fn current_order(&self) -> i32;

    fn sort_scope(&self) -> Condition {
        db::all(std::iter::empty::<Condition>())
    }

    fn set_sort_order(&self, position: i32) -> impl Future<Output = laravel::Result<Self>> + Send + '_;

    fn move_to(&self, position: i32) -> impl Future<Output = laravel::Result<Self>> + Send + '_ {
        async move {
            let current = self.current_order();

            if current == position {
                return Ok(self.clone());
            }

            let column = Self::order_column();

            let connection = match Self::META.connection {
                Some(name) => db::connection(name)?,
                None => db::default_connection()?,
            };

            connection
                .transaction(async |_| {
                    if position < current {
                        Self::sort_query()
                            .filter(self.sort_scope())
                            .filter(column.ge(position))
                            .filter(column.lt(current))
                            .increment(column, 1)
                            .await?;
                    } else {
                        Self::sort_query()
                            .filter(self.sort_scope())
                            .filter(column.gt(current))
                            .filter(column.le(position))
                            .decrement(column, 1)
                            .await?;
                    }

                    self.set_sort_order(position).await
                })
                .await
        }
    }

    fn move_to_start(&self) -> impl Future<Output = laravel::Result<Self>> + Send + '_ {
        self.move_to(1)
    }

    fn move_to_end(&self) -> impl Future<Output = laravel::Result<Self>> + Send + '_ {
        async move {
            let column = Self::order_column();

            let max_order: Option<i32> = Self::sort_query().filter(self.sort_scope()).max(column).await?;

            match max_order {
                Some(position) => self.move_to(position).await,
                None => Ok(self.clone()),
            }
        }
    }

    fn reorder_after_delete(&self) -> impl Future<Output = laravel::Result<()>> + Send + '_ {
        async move {
            let column = Self::order_column();
            let current = self.current_order();

            Self::sort_query()
                .filter(self.sort_scope())
                .filter(column.gt(current))
                .decrement(column, 1)
                .await?;

            Ok(())
        }
    }
}
