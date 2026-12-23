<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="SnowID ロゴ" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>PostgreSQL 用 SnowID</h1>
  <p>PostgreSQL 内で動作する Snowflake ID ジェネレーター。<br>時刻順にソートされる <code>bigint</code> 主キー。最大 1,024 ノード間で一意です。</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <b>日本語</b> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## クイックスタート

拡張機能を読み込み済みの PostgreSQL 19 を起動します。

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

次に、列のデフォルト値に指定します。

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

`1` はテーブル ID です。テーブルごとに異なる番号を割り当てると、それぞれに独立したジェネレーターが使われます。

PostgreSQL 18 または 19 をすでに運用している場合は、[インストール](#インストール)を参照してください。

## ID の構造

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="bigint 値 151819733950271234 は、42 ビットのタイムスタンプ、10 ビットのノード ID、12 ビットのシーケンスに分解されます。同じ ID を Base62 で表すと BDKpYLONVK です。" src="../../assets/snowid-layout-light.svg" width="720">
</picture>

タイムスタンプが先頭に来るため、新しい行はインデックスの末尾に追加されます。また、キーには作成時刻も含まれています。

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

URL や公開 API 向けに、`snowid_generate_base62()` は同じ形式の ID を短い英数字の文字列として返します。

## UUID やシーケンスとの比較

| | キーサイズ | インデックス（1,000万行） | 時刻順ソート | ノード間の一意性 |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 バイト | 214 MB | あり | あり（最大 1,024） |
| `bigserial` | 8 バイト | 214 MB | なし | なし |
| UUIDv7 | 16 バイト | 301 MB | あり | あり |
| UUIDv4 | 16 バイト | 386 MB | なし | あり |

<sub>PostgreSQL 19.0 で 1,000万件を挿入した後の主キーインデックスのサイズ。</sub>

ノード ID を割り当てられない場合や、クライアント側でキーを生成する場合は、UUIDv7 を選んでください。データベースが 1 つだけで、キーにタイムスタンプが不要なら、`bigserial` の方がシンプルです。

## インストール

| 方法 | 入手方法 |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Linux バイナリ](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [最新リリース](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [ソース](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18 と 19 に対応しており、`amd64` と `arm64` のイメージとバイナリを提供しています。Docker イメージを使わない場合は、`postgresql.conf` に拡張機能を追加して再起動してください。

```ini
shared_preload_libraries = 'pg_snowid'
```

## 複数ノードの運用

各サーバーはノード `1` として起動します。複数のサーバーが同じデータに対して ID を生成する場合は、各サーバーに 0 から 1023 の範囲で異なるノード ID を割り当ててください。

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> この設定はメモリ上に保持されます。再起動のたびに、最初の ID を生成する前に再度設定してください。

## 関数

| 関数 | 戻り値 |
| --- | --- |
| `snowid_generate(table_id)` | 新しい `bigint` ID |
| `snowid_generate_base62(table_id)` | 新しい ID（Base62 の文字列） |
| `snowid_generate_batch(table_id, count)` | ID の配列（最大 100,000 個） |
| `snowid_get_timestamp(id)` | 2024-01-01 UTC からのミリ秒数 |
| `snowid_set_node(node)` | なし（このサーバーのノード ID を設定します） |

各ジェネレーターは 1 ミリ秒あたり 4,096 個の ID を発行できます。それを超える分は、待たずに次のミリ秒の枠を前借りします。タイムスタンプが現在時刻より先に進んではならない場合は、`snowid_try_generate` 系の関数を使ってください。

[リファレンス](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) では、すべての関数、制限事項、ジェネレーターの仕組みを説明しています。

## 関連プロジェクト

SnowID は、動画・画像・フィード向けのメディアインフラを手がける [Rixl](https://rixl.com) が開発しています。同じ ID 形式は [Rust](https://github.com/rixlhq/snowid-rust) と [Go](https://github.com/rixlhq/snowid-go) でも利用できます。

[MIT License](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE) のもとで公開されています。

この README は翻訳版であり、最新版は [English README](../../README.md) です。
