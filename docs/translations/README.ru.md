<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="Логотип SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID для PostgreSQL</h1>
  <p>Генератор Snowflake ID, который работает внутри PostgreSQL.<br>Сортируемые по времени первичные ключи <code>bigint</code>, уникальные на всех узлах (до 1024).</p>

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
  <a href="README.ko.md">한국어</a> ·
  <b>Русский</b> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Быстрый старт

Запустите PostgreSQL 19 с уже загруженным расширением:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Затем используйте генератор как значение по умолчанию для столбца:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

Здесь `1` — это идентификатор таблицы. Задайте каждой таблице свой номер, и каждая получит независимый генератор.

У вас уже работает PostgreSQL 18 или 19? См. [Установка](#установка).

## Что внутри ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="Значение bigint 151819733950271234 разбивается на 42-битную метку времени, 10-битный идентификатор узла и 12-битную последовательность. В Base62 тот же ID — BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Метка времени идёт первой, поэтому новые строки попадают в конец индекса. Это также означает, что время создания уже содержится в ключе:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

Для URL и публичных API `snowid_generate_base62()` возвращает такой же ID в виде короткой строки из букв и цифр.

## Сравнение с UUID и последовательностями

| | Размер ключа | Индекс, 10 млн строк | Сортировка по времени | Уникальность на всех узлах |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 байт | 214 МБ | Да | Да, до 1024 |
| `bigserial` | 8 байт | 214 МБ | Нет | Нет |
| UUIDv7 | 16 байт | 301 МБ | Да | Да |
| UUIDv4 | 16 байт | 386 МБ | Нет | Да |

<sub>Размер индекса первичного ключа после 10 миллионов вставок в PostgreSQL 19.0.</sub>

Выбирайте UUIDv7, если вы не можете назначать идентификаторы узлов или если клиенты сами генерируют ключи. Если у вас одна база данных и метки времени в ключах не нужны, проще использовать `bigserial`.

## Установка

| Способ | Как получить |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Бинарные файлы для Linux](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Последний релиз](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Исходный код](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

Поддерживаются PostgreSQL 18 и 19; есть образы и бинарные файлы для `amd64` и `arm64`. Если вы не используете Docker-образ, добавьте расширение в `postgresql.conf` и перезапустите сервер:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Запуск нескольких узлов

Каждый сервер запускается как узел `1`. Если несколько серверов генерируют ID для одних и тех же данных, задайте каждому свой идентификатор узла от 0 до 1023:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> Настройка хранится в памяти. Задавайте её заново после каждого перезапуска, до генерации первого ID.

## Функции

| Функция | Возвращает |
| --- | --- |
| `snowid_generate(table_id)` | Новый ID типа `bigint` |
| `snowid_generate_base62(table_id)` | Новый ID в виде строки Base62 |
| `snowid_generate_batch(table_id, count)` | Массив до 100 000 ID |
| `snowid_get_timestamp(id)` | Миллисекунды с 2024-01-01 UTC |
| `snowid_set_node(node)` | Ничего; задаёт идентификатор узла этого сервера |

Каждый генератор может выдавать 4096 ID в миллисекунду. Сверх этого лимита он не ждёт, а заимствует ID из следующей миллисекунды. Если метки времени никогда не должны опережать часы, используйте варианты `snowid_try_generate`.

В [справочнике](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) описаны все функции, ограничения и принцип работы генераторов.

## Связанные проекты

SnowID создаёт [Rixl](https://rixl.com) — медиаинфраструктура для видео, изображений и лент контента. Тот же формат ID доступен для [Rust](https://github.com/rixlhq/snowid-rust) и [Go](https://github.com/rixlhq/snowid-go).

Распространяется по [лицензии MIT](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).

Это перевод; самая актуальная версия — [английский README](../../README.md).
