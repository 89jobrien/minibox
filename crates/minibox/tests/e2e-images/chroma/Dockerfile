# hadolint ignore=DL3007
FROM chromadb/chroma:latest
ENV IS_PERSISTENT=TRUE
ENV ANONYMIZED_TELEMETRY=FALSE
ENV CHROMA_SERVER_HOST=0.0.0.0
COPY chroma.env /etc/minibox-e2e/chroma.env
WORKDIR /data
