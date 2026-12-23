<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="Logotipo de SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID para PostgreSQL</h1>
  <p>Un generador de IDs Snowflake que se ejecuta dentro de PostgreSQL.<br>Claves primarias <code>bigint</code> ordenadas por tiempo, únicas en hasta 1.024 nodos.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <b>Español</b> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Inicio rápido

Inicia PostgreSQL 19 con la extensión ya cargada:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Después, úsala como valor por defecto de una columna:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

El `1` es un ID de tabla. Asigna un número distinto a cada tabla y cada una obtendrá un generador independiente.

¿Ya usas PostgreSQL 18 o 19? Consulta [Instalación](#instalación).

## Qué contiene un ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="El bigint 151819733950271234 se divide en una marca de tiempo de 42 bits, un ID de nodo de 10 bits y una secuencia de 12 bits. En Base62, el mismo ID es BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

La marca de tiempo va primero, así que las filas nuevas se añaden al final del índice. Además, esto significa que la fecha de creación ya está en la clave:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

Para URLs y APIs públicas, `snowid_generate_base62()` devuelve el mismo tipo de ID como una cadena corta de letras y dígitos.

## Comparación con UUIDs y secuencias

| | Tamaño de clave | Índice, 10 M de filas | Ordenado por tiempo | Único entre nodos |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 bytes | 214 MB | Sí | Sí, hasta 1.024 |
| `bigserial` | 8 bytes | 214 MB | No | No |
| UUIDv7 | 16 bytes | 301 MB | Sí | Sí |
| UUIDv4 | 16 bytes | 386 MB | No | Sí |

<sub>Tamaño del índice de la clave primaria tras 10 millones de inserciones en PostgreSQL 19.0.</sub>

Elige UUIDv7 si no puedes asignar IDs de nodo o si los clientes generan sus propias claves. Si tienes una sola base de datos y no necesitas marcas de tiempo en tus claves, `bigserial` es más simple.

## Instalación

| Método | Cómo obtenerlo |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Binarios de Linux](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Última versión](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Código fuente](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

Se admiten PostgreSQL 18 y 19, con imágenes y binarios para `amd64` y `arm64`. A menos que uses la imagen de Docker, añade la extensión a `postgresql.conf` y reinicia:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Ejecutar más de un nodo

Cada servidor arranca como nodo `1`. Si varios servidores generan IDs para los mismos datos, asigna a cada uno un ID de nodo distinto, de 0 a 1023:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> La configuración se guarda en memoria. Vuelve a establecerla después de cada reinicio, antes de generar el primer ID.

## Funciones

| Función | Devuelve |
| --- | --- |
| `snowid_generate(table_id)` | Un nuevo ID `bigint` |
| `snowid_generate_base62(table_id)` | Un nuevo ID como texto Base62 |
| `snowid_generate_batch(table_id, count)` | Un array de hasta 100.000 IDs |
| `snowid_get_timestamp(id)` | Milisegundos desde el 2024-01-01 UTC |
| `snowid_set_node(node)` | Nada; establece el ID de nodo de este servidor |

Cada generador puede emitir 4.096 IDs por milisegundo. Superado ese límite, toma IDs prestados del milisegundo siguiente en lugar de esperar. Si las marcas de tiempo nunca deben adelantarse al reloj, usa las variantes `snowid_try_generate`.

La [referencia](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) describe todas las funciones, los límites y el funcionamiento de los generadores.

## Proyectos relacionados

SnowID está desarrollado por [Rixl](https://rixl.com), infraestructura multimedia para video, imágenes y feeds. El mismo formato de ID está disponible para [Rust](https://github.com/rixlhq/snowid-rust) y [Go](https://github.com/rixlhq/snowid-go).

Publicado bajo la [licencia MIT](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).

Este documento es una traducción y el [README en inglés](../../README.md) es la versión más actualizada.
