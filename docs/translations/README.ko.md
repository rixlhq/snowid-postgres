<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="SnowID 로고" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>PostgreSQL용 SnowID</h1>
  <p>PostgreSQL 내부에서 실행되는 Snowflake ID 생성기.<br>시간순으로 정렬되며 최대 1,024개 노드에 걸쳐 고유한 <code>bigint</code> 기본 키.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>한국어</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## 빠른 시작

확장 기능이 미리 로드된 PostgreSQL 19를 실행하세요.

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

그런 다음 컬럼 기본값으로 지정해 사용하세요.

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

`1`은 테이블 ID입니다. 테이블마다 다른 번호를 지정하면 각각 독립된 생성기를 갖게 됩니다.

이미 PostgreSQL 18 또는 19를 실행 중인가요? [설치](#설치)를 참고하세요.

## ID의 구성

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="bigint 151819733950271234가 42비트 타임스탬프, 10비트 노드 ID, 12비트 시퀀스로 나뉩니다. Base62로 표현하면 같은 ID는 BDKpYLONVK입니다." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

타임스탬프가 맨 앞에 오므로 새 행은 인덱스 끝에 추가됩니다. 또한 생성 시각이 이미 키에 담겨 있다는 뜻이기도 합니다.

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

URL이나 공개 API에서 쓸 수 있도록, `snowid_generate_base62()`는 같은 종류의 ID를 영문자와 숫자로 된 짧은 문자열로 반환합니다.

## UUID, 시퀀스와의 비교

| | 키 크기 | 인덱스(1,000만 행) | 시간순 정렬 | 노드 간 고유성 |
| --- | --- | --- | --- | --- |
| **SnowID** | 8바이트 | 214 MB | 예 | 예, 최대 1,024개 |
| `bigserial` | 8바이트 | 214 MB | 아니요 | 아니요 |
| UUIDv7 | 16바이트 | 301 MB | 예 | 예 |
| UUIDv4 | 16바이트 | 386 MB | 아니요 | 예 |

<sub>PostgreSQL 19.0에서 1,000만 건을 삽입한 후의 기본 키 인덱스 크기.</sub>

노드 ID를 할당할 수 없거나 클라이언트가 직접 키를 생성한다면 UUIDv7을 선택하세요. 데이터베이스가 하나뿐이고 키에 타임스탬프가 필요 없다면 `bigserial`이 더 간단합니다.

## 설치

| 방식 | 받는 방법 |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Linux 바이너리](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [최신 릴리스](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [소스](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18과 19를 지원하며, `amd64`와 `arm64`용 이미지 및 바이너리를 제공합니다. Docker 이미지를 사용하지 않는다면 `postgresql.conf`에 확장 기능을 추가하고 재시작하세요.

```ini
shared_preload_libraries = 'pg_snowid'
```

## 여러 노드 실행

모든 서버는 노드 `1`로 시작합니다. 여러 서버가 같은 데이터에 쓸 ID를 생성한다면 서버마다 0부터 1023 사이의 서로 다른 노드 ID를 지정하세요.

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> 이 설정은 메모리에만 유지됩니다. 재시작할 때마다 첫 ID를 생성하기 전에 다시 설정해야 합니다.

## 함수

| 함수 | 반환값 |
| --- | --- |
| `snowid_generate(table_id)` | 새 `bigint` ID |
| `snowid_generate_base62(table_id)` | Base62 문자열 형태의 새 ID |
| `snowid_generate_batch(table_id, count)` | ID 배열(최대 100,000개) |
| `snowid_get_timestamp(id)` | 2024-01-01 UTC부터 경과한 밀리초 |
| `snowid_set_node(node)` | 없음(이 서버의 노드 ID를 설정) |

각 생성기는 밀리초당 4,096개의 ID를 발급할 수 있습니다. 이를 넘으면 기다리지 않고 다음 밀리초의 ID를 당겨 씁니다. 타임스탬프가 시계보다 앞서 나가면 안 된다면 `snowid_try_generate` 계열 함수를 사용하세요.

[레퍼런스](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)에서 모든 함수와 제한 사항, 생성기의 동작 방식을 확인할 수 있습니다.

## 관련 프로젝트

SnowID는 [Rixl](https://rixl.com)에서 만들었습니다. Rixl은 영상, 이미지, 피드를 위한 미디어 인프라입니다. 같은 ID 형식을 [Rust](https://github.com/rixlhq/snowid-rust)와 [Go](https://github.com/rixlhq/snowid-go)에서도 사용할 수 있습니다.

[MIT 라이선스](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE)에 따라 배포됩니다.

이 문서는 번역본이며, 가장 최신 버전은 [English README](../../README.md)입니다.
