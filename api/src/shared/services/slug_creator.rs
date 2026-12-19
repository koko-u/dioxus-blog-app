use better_default::Default as BetterDefault;
use futures_util::future;

use crate::errors;
use crate::shared;

#[derive(Debug, Copy, Clone, Eq, PartialEq, BetterDefault)]
pub struct SlugCreator {
    #[default(100)]
    max_count: usize,
}

impl SlugCreator {
    pub fn new(max_count: usize) -> Self {
        Self { max_count }
    }

    /// コマンドの文字列から slug を生成し、登録処理を実行します。
    ///
    /// `command` は [`shared::commands::SlugSource`] を実装し、slug の元となる
    /// 文字列を返す必要があります。`try_create` にはトランザクションと生成された slug を
    /// 受け取り、登録結果を返す非同期クロージャを渡します。
    ///
    /// 登録処理が一意制約違反を返した場合は、元の slug に `-1`、`-2`、…を
    /// 付けて再試行します。それ以外のエラーはそのまま返します。試行回数が
    /// `max_count - 1` 回に達した場合（`max_count <= 1` の場合は試行前）も
    /// エラーを返します。既定の `max_count` は 100 です。
    ///
    /// # 使用例
    ///
    /// ```ignore
    /// use futures_util::FutureExt as _;
    ///
    /// // command は SlugSource を実装し、tx は開始済みのトランザクション。
    /// let category = slug_creator
    ///     .create(&command, tx, |tx, slug| {
    ///         let categories = repository.categories.clone();
    ///         let name = command.name.clone();
    ///         async move { categories.insert(tx, &name, slug, user_id).await }.boxed()
    ///     })
    ///     .await?;
    /// ```
    pub async fn create<C, F, X1, M>(
        &self,
        command: &C,
        tx: &X1,
        try_create: F,
    ) -> Result<M, errors::ServerError>
    where
        C: shared::commands::SlugSource,
        C::Source: AsRef<str>,
        X1: sea_orm::TransactionTrait,
        F: for<'s> Fn(&'s X1::Transaction, &'s str) -> future::BoxFuture<'s, Result<M, errors::ServerError>>,
    {
        use sea_orm::TransactionSession as _;

        let slug_source = command.source();
        let trial_limit = self.max_count;

        // try to create category
        let base_slug = rslug::slugify!(slug_source.as_ref());
        let mut slug = base_slug.clone();

        let mut i = 1;
        let created = loop {
            if i >= trial_limit {
                let error = shared::SlugError {
                    message: "Failed to create category slug".to_string(),
                    max_count: trial_limit,
                };
                return Err(error.into());
            }

            // ループのたびにネストしたトランザクションを作成する
            let attempt_tx = tx.begin().await?;

            let created = try_create(&attempt_tx, &slug).await;
            match created {
                Ok(created) => {
                    // successfully created with the slug
                    attempt_tx.commit().await?;

                    break created;
                }
                Err(error) if error.is_unique_violation() => {
                    attempt_tx.rollback().await?;

                    // slug already exists, try again with a new slug
                    slug = format!("{base_slug}-{i}");
                    i += 1;

                    continue;
                }
                Err(error) => {
                    attempt_tx.rollback().await?;

                    // database error
                    return Err(error);
                }
            }
        };

        Ok(created)
    }

    //
    // /// コマンドの文字列から slug を生成し、登録処理を実行します。
    // ///
    // /// `command` は [`shared::commands::SlugSource`] を実装し、slug の元となる
    // /// 文字列を返す必要があります。`create` にはトランザクションと生成された slug を
    // /// 受け取り、登録結果を返す非同期クロージャを渡します。
    // ///
    // /// 登録処理が一意制約違反を返した場合は、元の slug に `-1`、`-2`、…を
    // /// 付けて再試行します。それ以外のエラーはそのまま返します。試行回数が
    // /// `max_count - 1` 回に達した場合（`max_count <= 1` の場合は試行前）も
    // /// エラーを返します。既定の `max_count` は 100 です。
    // ///
    // /// # 使用例
    // ///
    // /// ```ignore
    // /// use futures_util::FutureExt as _;
    // ///
    // /// // command は SlugSource を実装し、tx は開始済みのトランザクション。
    // /// let category = slug_creator
    // ///     .create(&command, tx, |tx, slug| {
    // ///         let categories = repository.categories.clone();
    // ///         let name = command.name.clone();
    // ///         async move { categories.insert(tx, &name, slug, user_id).await }.boxed()
    // ///     })
    // ///     .await?;
    // /// ```
    // pub async fn create<C, M, F>(
    //     &self,
    //     command: &C,
    //     tx: &mut shared::Tx<'_>,
    //     create: F,
    // ) -> Result<M, errors::ServerError>
    // where
    //     C: shared::commands::SlugSource,
    //     C::Source: AsRef<str>,
    //     F: for<'a> Fn(
    //         &'a mut shared::Tx<'_>,
    //         &'a str,
    //     ) -> future::BoxFuture<'a, Result<M, errors::ServerError>>,
    // {
    //     let slug_source = command.source();
    //     let trial_limit = self.max_count;
    //
    //     // try to create category
    //     let base_slug = rslug::slugify!(slug_source.as_ref());
    //     let mut slug = base_slug.clone();
    //
    //     let mut i = 1;
    //     let created = loop {
    //         if i >= trial_limit {
    //             let error = shared::SlugError {
    //                 message: "Failed to create category slug".to_string(),
    //                 max_count: trial_limit,
    //             };
    //             return Err(error.into());
    //         }
    //
    //         // ループのたびにネストしたトランザクションを作成する
    //         let mut attempt_tx = tx.begin_nested().await?;
    //
    //         let created = create(&mut attempt_tx, &slug).await;
    //         match created {
    //             Ok(created) => {
    //                 // successfully created with the slug
    //                 attempt_tx.commit().await?;
    //
    //                 break created;
    //             }
    //             Err(error) if error.is_unique_violation() => {
    //                 attempt_tx.rollback().await?;
    //
    //                 // slug already exists, try again with a new slug
    //                 slug = format!("{base_slug}-{i}");
    //                 i += 1;
    //
    //                 continue;
    //             }
    //             Err(error) => {
    //                 attempt_tx.rollback().await?;
    //
    //                 // database error
    //                 return Err(error);
    //             }
    //         }
    //     };
    //
    //     Ok(created)
    // }
}
