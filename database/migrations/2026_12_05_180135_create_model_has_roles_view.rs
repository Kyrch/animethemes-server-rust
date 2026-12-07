use laravel::db::AnyConnection;

pub async fn migrate(connection: &AnyConnection) -> laravel::Result<()> {
    connection
        .query(
            r#"
            CREATE OR REPLACE VIEW model_has_roles AS
            SELECT
                user_id AS model_id,
                user_type AS model_type,
                role_id
            FROM user_roles
            "#,
        )
        .statement()
        .await?;

    Ok(())
}
