- Users
    - システムを利用するユーザー
    - 個人を特定する情報を保持する
- Categories
    - コンテンツに関連するさまざまなカテゴリまたはトピックを表します
- Posts
    - 個々のブログ記事や投稿を表し、タイトル、内容、メタデータが含まれます。
- Comments
    - ユーザーが投稿に対して行ったコメントや返信を表します
- Tags
    - 投稿に関連付けられたタグやキーワードを表し、コンテンツを分類および整理するために使用されます。
- Post_Tags
    - 投稿とタグの関連性を表します
- Tokens
    - 認証やその他の目的で使用されるトークンまたはコードを表します。

```mermaid
erDiagram
    users {
        uuid id PK
        string display_name "NULLABLE"
        bool is_active "DEFAULT true"
    }
    categories {
        uuid id PK
        string name "NOT NULL"
        string slug "UNIQUE"
    }
    posts {
        uuid id PK
        string title "NOT NULL"
        string content "NULLABLE"
        string slug "UNIQUE"
        uuid user_id FK
        uuid category_id FK
    }
    comments {
        uuid id PK
        string content "NOT NULL"
        uuid user_id FK
        uuid post_id FK
    }
    tags {
        uuid id PK
        string name "UNIQUE"
    }
    users ||--o{ posts: "user has many posts"
    categories ||--o{ posts: "post has a category"
    users ||--o{ comments: "user create comments"
    comments }o--|| posts: "post has some comments"
    posts }o--o{ tags: "post attach tags"
```

## users

| id | name  |
|----|-------|
| 10 | alice |
| 20 | bob   |

## posts

| id | title  | ... | user_id   |
|----|--------|-----|-----------|
| 1  | title1 | ... | 10(alice) | -- no tags
| 2  | title2 | ... | 10(alice) | -- angular, vue
| 3  | title3 | ... | 2(bob)    | -- vue

## tags

| id  | name    | user_id   |
|-----|---------|-----------|
| 100 | angular | 10(alice) |
| 200 | vue     | 10(alice) |
| 300 | react   | 20(bob)   |
| 400 | vue     | 20(bob)   |

## post_tags

| post_id   | tag_id       | user_id   |
|-----------|--------------|-----------|
| 2(title2) | 100(angular) | 10(alice) |
| 2(title2) | 200(vue)     | 10(alice) |
| 3(title3) | 400(vue)     | 20(bob)   |