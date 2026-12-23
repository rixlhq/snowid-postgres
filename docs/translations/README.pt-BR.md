<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="Logo do SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID para PostgreSQL</h1>
  <p>Um gerador de IDs Snowflake que roda dentro do PostgreSQL.<br>Chaves primárias <code>bigint</code> ordenadas por tempo, únicas em até 1.024 nós.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>Português</b> ·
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

## Início rápido

Inicie o PostgreSQL 19 com a extensão já carregada:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Depois, use-a como valor padrão de uma coluna:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

O `1` é um ID de tabela. Dê a cada tabela seu próprio número, e cada uma recebe um gerador independente.

Já está rodando o PostgreSQL 18 ou 19? Consulte [Instalação](#instalação).

## O que há em um ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="O bigint 151819733950271234 se divide em um timestamp de 42 bits, um ID de nó de 10 bits e uma sequência de 12 bits. Em Base62, o mesmo ID é BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

O timestamp vem primeiro, então as novas linhas vão para o final do índice. Isso também significa que o momento da criação já está na chave:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

Para URLs e APIs públicas, `snowid_generate_base62()` retorna o mesmo tipo de ID como uma string curta de letras e dígitos.

## Comparação com UUIDs e sequências

| | Tamanho da chave | Índice, 10M de linhas | Ordenado por tempo | Único entre nós |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 bytes | 214 MB | Sim | Sim, até 1.024 |
| `bigserial` | 8 bytes | 214 MB | Não | Não |
| UUIDv7 | 16 bytes | 301 MB | Sim | Sim |
| UUIDv4 | 16 bytes | 386 MB | Não | Sim |

<sub>Tamanho do índice da chave primária após 10 milhões de inserções no PostgreSQL 19.0.</sub>

Escolha UUIDv7 se você não puder atribuir IDs de nó, ou se os clientes gerarem as próprias chaves. Se você tem um único banco de dados e não precisa de timestamps nas chaves, `bigserial` é mais simples.

## Instalação

| Método | Como obter |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Binários para Linux](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Última versão](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Código-fonte](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

Há suporte para o PostgreSQL 18 e 19, com imagens e binários para `amd64` e `arm64`. A menos que você use a imagem Docker, adicione a extensão ao `postgresql.conf` e reinicie:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Como executar mais de um nó

Todo servidor começa como o nó `1`. Se vários servidores gerarem IDs para os mesmos dados, atribua a cada um deles um ID de nó diferente, de 0 a 1023:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> A configuração fica armazenada em memória. Defina-a novamente após cada reinicialização, antes que o primeiro ID seja gerado.

## Funções

| Função | Retorna |
| --- | --- |
| `snowid_generate(table_id)` | Um novo ID `bigint` |
| `snowid_generate_base62(table_id)` | Um novo ID como texto Base62 |
| `snowid_generate_batch(table_id, count)` | Um array de até 100.000 IDs |
| `snowid_get_timestamp(id)` | Milissegundos desde 2024-01-01 UTC |
| `snowid_set_node(node)` | Nada; define o ID de nó deste servidor |

Cada gerador pode emitir 4.096 IDs por milissegundo. Acima disso, ele pega IDs emprestados do milissegundo seguinte em vez de esperar. Se os timestamps nunca puderem ficar à frente do relógio, use as variantes `snowid_try_generate`.

A [referência](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) cobre todas as funções, os limites e o funcionamento dos geradores.

## Projetos relacionados

O SnowID é desenvolvido pela [Rixl](https://rixl.com), infraestrutura de mídia para vídeo, imagens e feeds. O mesmo formato de ID está disponível para [Rust](https://github.com/rixlhq/snowid-rust) e [Go](https://github.com/rixlhq/snowid-go).

Publicado sob a [Licença MIT](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).

Esta é uma tradução; o [README em inglês](../../README.md) é a versão mais atualizada.
