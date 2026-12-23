<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="SnowID 徽标" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>PostgreSQL 版 SnowID</h1>
  <p>在 PostgreSQL 内部运行的 Snowflake ID 生成器。<br>时间有序的 <code>bigint</code> 主键，在最多 1,024 个节点间保持唯一。</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## 快速开始

启动一个已预先加载本扩展的 PostgreSQL 19：

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

然后把它用作列的默认值：

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

其中的 `1` 是表 ID。给每张表分配不同的编号，每张表就会有自己独立的生成器。

已经在运行 PostgreSQL 18 或 19？请参阅[安装](#安装)。

## ID 的构成

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="bigint 类型的 151819733950271234 拆分为 42 位时间戳、10 位节点 ID 和 12 位序列号。同一个 ID 用 Base62 表示为 BDKpYLONVK。" src="../../assets/snowid-layout-light.svg" width="720">
</picture>

时间戳排在前面，因此新行会落在索引的末尾。这也意味着创建时间已经包含在键里：

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

用于 URL 和公开 API 时，可以调用 `snowid_generate_base62()`，它以字母和数字组成的短字符串形式返回同一种 ID。

## 与 UUID 和序列的对比

| | 键大小 | 索引（1000 万行） | 时间有序 | 跨节点唯一 |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 字节 | 214 MB | 是 | 是，最多 1,024 个节点 |
| `bigserial` | 8 字节 | 214 MB | 否 | 否 |
| UUIDv7 | 16 字节 | 301 MB | 是 | 是 |
| UUIDv4 | 16 字节 | 386 MB | 否 | 是 |

<sub>在 PostgreSQL 19.0 上插入 1000 万行后的主键索引大小。</sub>

如果你无法分配节点 ID，或者客户端会自行生成键，请选择 UUIDv7。如果你只有一个数据库，而且键里不需要时间戳，那么 `bigserial` 更简单。

## 安装

| 方法 | 获取方式 |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Linux 二进制文件](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [最新版本](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [源码](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

支持 PostgreSQL 18 和 19，并提供面向 `amd64` 和 `arm64` 的镜像与二进制文件。如果不使用 Docker 镜像，需要在 `postgresql.conf` 中添加该扩展，然后重启：

```ini
shared_preload_libraries = 'pg_snowid'
```

## 运行多个节点

每台服务器启动时都是节点 `1`。如果多台服务器为同一份数据生成 ID，请给每台服务器分配一个 0 到 1023 之间互不相同的节点 ID：

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> 该设置只保存在内存中。每次重启后，都必须在生成第一个 ID 之前重新设置。

## 函数

| 函数 | 返回值 |
| --- | --- |
| `snowid_generate(table_id)` | 新的 `bigint` ID |
| `snowid_generate_base62(table_id)` | Base62 文本形式的新 ID |
| `snowid_generate_batch(table_id, count)` | ID 数组，最多 100,000 个 |
| `snowid_get_timestamp(id)` | 自 2024-01-01 UTC 起的毫秒数 |
| `snowid_set_node(node)` | 无返回值；设置当前服务器的节点 ID |

每个生成器每毫秒最多可生成 4,096 个 ID。超出后，它不会等待，而是借用下一毫秒的配额。如果时间戳绝不能超前于系统时钟，请使用 `snowid_try_generate` 系列函数。

[参考文档](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)介绍了所有函数、各项限制以及生成器的工作原理。

## 相关项目

SnowID 由 [Rixl](https://rixl.com) 开发，Rixl 是面向视频、图片和信息流的媒体基础设施。同样的 ID 格式也有 [Rust](https://github.com/rixlhq/snowid-rust) 和 [Go](https://github.com/rixlhq/snowid-go) 版本。

基于 [MIT 许可证](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE)发布。

本文档是翻译版本，最新内容请以[英文 README](../../README.md) 为准。
