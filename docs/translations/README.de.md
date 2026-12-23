<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="SnowID-Logo" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID für PostgreSQL</h1>
  <p>Ein Snowflake-ID-Generator, der innerhalb von PostgreSQL läuft.<br>Zeitsortierte <code>bigint</code>-Primärschlüssel, eindeutig über bis zu 1.024 Knoten hinweg.</p>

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
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Deutsch</b> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Schnellstart

Starte PostgreSQL 19 mit bereits geladener Erweiterung:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Verwende sie dann als Standardwert für eine Spalte:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

Die `1` ist eine Tabellen-ID. Gib jeder Tabelle eine eigene Nummer, dann bekommt jede einen unabhängigen Generator.

Du nutzt bereits PostgreSQL 18 oder 19? Siehe [Installation](#installation).

## Was eine ID enthält

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="Der bigint 151819733950271234 besteht aus einem 42-Bit-Zeitstempel, einer 10-Bit-Knoten-ID und einer 12-Bit-Sequenz. In Base62 ist dieselbe ID BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Der Zeitstempel steht vorne, sodass neue Zeilen am Ende des Index landen. Das bedeutet auch, dass der Erstellungszeitpunkt bereits im Schlüssel steckt:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

Für URLs und öffentliche APIs gibt `snowid_generate_base62()` dieselbe Art von ID als kurzen String aus Buchstaben und Ziffern zurück.

## Vergleich mit UUIDs und Sequenzen

| | Schlüsselgröße | Index, 10 Mio. Zeilen | Zeitsortiert | Eindeutig über Knoten hinweg |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 Byte | 214 MB | Ja | Ja, bis zu 1.024 |
| `bigserial` | 8 Byte | 214 MB | Nein | Nein |
| UUIDv7 | 16 Byte | 301 MB | Ja | Ja |
| UUIDv4 | 16 Byte | 386 MB | Nein | Ja |

<sub>Größe des Primärschlüssel-Index nach 10 Millionen Inserts unter PostgreSQL 19.0.</sub>

Wähle UUIDv7, wenn du keine Knoten-IDs vergeben kannst oder wenn Clients ihre Schlüssel selbst erzeugen. Wenn du nur eine einzige Datenbank hast und keine Zeitstempel in den Schlüsseln brauchst, ist `bigserial` einfacher.

## Installation

| Methode | So bekommst du es |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Linux-Binärdateien](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Neuestes Release](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Quellcode](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18 und 19 werden unterstützt, mit Images und Binärdateien für `amd64` und `arm64`. Sofern du nicht das Docker-Image verwendest, trage die Erweiterung in `postgresql.conf` ein und starte den Server neu:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Mehr als einen Knoten betreiben

Jeder Server startet als Knoten `1`. Wenn mehrere Server IDs für dieselben Daten erzeugen, gib jedem eine eigene Knoten-ID von 0 bis 1023:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> Die Einstellung wird im Arbeitsspeicher gehalten. Setze sie nach jedem Neustart erneut, bevor die erste ID erzeugt wird.

## Funktionen

| Funktion | Gibt zurück |
| --- | --- |
| `snowid_generate(table_id)` | Eine neue `bigint`-ID |
| `snowid_generate_base62(table_id)` | Eine neue ID als Base62-Text |
| `snowid_generate_batch(table_id, count)` | Ein Array mit bis zu 100.000 IDs |
| `snowid_get_timestamp(id)` | Millisekunden seit 2024-01-01 UTC |
| `snowid_set_node(node)` | Nichts; setzt die Knoten-ID dieses Servers |

Jeder Generator kann 4.096 IDs pro Millisekunde ausgeben. Sind diese aufgebraucht, greift er auf die nächste Millisekunde vor, statt zu warten. Wenn Zeitstempel nie der Uhr vorauseilen dürfen, verwende die `snowid_try_generate`-Varianten.

Die [Referenz](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) beschreibt alle Funktionen, die Limits und die Arbeitsweise der Generatoren.

## Verwandte Projekte

SnowID wird von [Rixl](https://rixl.com) entwickelt, einer Medieninfrastruktur für Videos, Bilder und Feeds. Dasselbe ID-Format gibt es auch für [Rust](https://github.com/rixlhq/snowid-rust) und [Go](https://github.com/rixlhq/snowid-go).

Veröffentlicht unter der [MIT-Lizenz](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).

Dies ist eine Übersetzung; die [englische README](../../README.md) ist die aktuellste Version.
