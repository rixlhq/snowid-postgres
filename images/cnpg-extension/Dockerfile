# pg_snowid as a CloudNativePG extension image: files only, no PostgreSQL.
# CNPG mounts it read-only at /extensions/pg_snowid through a Kubernetes
# ImageVolume and adds share/ to extension_control_path and lib/ to
# dynamic_library_path. The layout matches CNPG's defaults, so a Cluster only
# needs the image reference.
#
# The build context must hold the `cargo pgrx package` output for this
# PostgreSQL major under artifacts/<arch>/ (the same layout the release
# workflow downloads for the other images).
FROM scratch

ARG PG_MAJOR
ARG TARGETARCH

COPY artifacts/${TARGETARCH}/usr/lib/postgresql/${PG_MAJOR}/lib/pg_snowid.so /lib/
COPY artifacts/${TARGETARCH}/usr/share/postgresql/${PG_MAJOR}/extension/ /share/extension/
COPY LICENSE /licenses/pg_snowid/LICENSE
