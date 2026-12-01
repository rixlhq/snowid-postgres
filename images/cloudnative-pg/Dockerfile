ARG PG_MAJOR=19
ARG PG_MINOR=0

FROM ghcr.io/cloudnative-pg/postgresql:${PG_MAJOR}.${PG_MINOR}-standard-trixie

ARG TARGETARCH

USER root
COPY artifacts/${TARGETARCH}/ /

RUN usermod -u 26 postgres
USER 26