<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="Logo SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID pour PostgreSQL</h1>
  <p>Un générateur d'ID Snowflake qui s'exécute dans PostgreSQL.<br>Clés primaires <code>bigint</code> triées chronologiquement, uniques sur un maximum de 1 024 nœuds.</p>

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
  <b>Français</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Démarrage rapide

Démarrez PostgreSQL 19 avec l'extension déjà chargée :

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Utilisez-la ensuite comme valeur par défaut d'une colonne :

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

Le `1` est un ID de table. Donnez à chaque table son propre numéro : chacune obtient alors un générateur indépendant.

Vous utilisez déjà PostgreSQL 18 ou 19 ? Consultez la section [Installation](#installation).

## Ce que contient un ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="Le bigint 151819733950271234 se décompose en un horodatage de 42 bits, un ID de nœud de 10 bits et une séquence de 12 bits. En Base62, ce même ID s'écrit BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

L'horodatage vient en premier : les nouvelles lignes arrivent donc en fin d'index. Cela signifie aussi que la date de création se trouve déjà dans la clé :

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

Pour les URL et les API publiques, `snowid_generate_base62()` renvoie le même type d'ID sous la forme d'une courte chaîne de lettres et de chiffres.

## Comparaison avec les UUID et les séquences

| | Taille de la clé | Index, 10 M de lignes | Tri chronologique | Unique entre nœuds |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 octets | 214 Mo | Oui | Oui, jusqu'à 1 024 |
| `bigserial` | 8 octets | 214 Mo | Non | Non |
| UUIDv7 | 16 octets | 301 Mo | Oui | Oui |
| UUIDv4 | 16 octets | 386 Mo | Non | Oui |

<sub>Taille de l'index de clé primaire après 10 millions d'insertions sur PostgreSQL 19.0.</sub>

Choisissez UUIDv7 si vous ne pouvez pas attribuer d'ID de nœud, ou si les clients génèrent leurs propres clés. Si vous n'avez qu'une seule base de données et que vous n'avez pas besoin d'horodatages dans vos clés, `bigserial` est plus simple.

## Installation

| Méthode | Pour l'obtenir |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Binaires Linux](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Dernière version](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Source](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18 et 19 sont pris en charge, avec des images et des binaires pour `amd64` et `arm64`. Sauf si vous utilisez l'image Docker, ajoutez l'extension à `postgresql.conf` puis redémarrez :

```ini
shared_preload_libraries = 'pg_snowid'
```

## Exécuter plusieurs nœuds

Chaque serveur démarre en tant que nœud `1`. Si plusieurs serveurs génèrent des ID pour les mêmes données, attribuez à chacun un ID de nœud différent, de 0 à 1023 :

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> Ce réglage est conservé en mémoire. Redéfinissez-le après chaque redémarrage, avant de générer le premier ID.

## Fonctions

| Fonction | Renvoie |
| --- | --- |
| `snowid_generate(table_id)` | Un nouvel ID `bigint` |
| `snowid_generate_base62(table_id)` | Un nouvel ID sous forme de texte Base62 |
| `snowid_generate_batch(table_id, count)` | Un tableau contenant jusqu'à 100 000 ID |
| `snowid_get_timestamp(id)` | Millisecondes écoulées depuis le 1er janvier 2024 (UTC) |
| `snowid_set_node(node)` | Rien ; définit l'ID de nœud de ce serveur |

Chaque générateur peut émettre 4 096 ID par milliseconde. Au-delà, il puise dans la milliseconde suivante au lieu d'attendre. Si les horodatages ne doivent jamais prendre d'avance sur l'horloge, utilisez les variantes `snowid_try_generate`.

La [référence](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) décrit toutes les fonctions, les limites et le fonctionnement des générateurs.

## Projets associés

SnowID est développé par [Rixl](https://rixl.com), une infrastructure média pour la vidéo, les images et les flux. Le même format d'ID est disponible pour [Rust](https://github.com/rixlhq/snowid-rust) et [Go](https://github.com/rixlhq/snowid-go).

Publié sous la [licence MIT](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).

Ce document est une traduction ; le [README en anglais](../../README.md) est la version la plus à jour.
