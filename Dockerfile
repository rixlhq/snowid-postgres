ARG PG_MAJOR=19
ARG PGRX=0.20.1

FROM quay.io/coredb/pgrx-builder:pg${PG_MAJOR}-pgrx${PGRX}

ARG PG_MAJOR=19
ARG PGRX=0.20.1

WORKDIR /app

COPY --chown=postgres:postgres . .

ARG EXTENSION_NAME
ARG EXTENSION_VERSION

RUN cargo pgrx package
