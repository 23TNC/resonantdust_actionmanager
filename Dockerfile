FROM debian:bookworm-slim
COPY target/release/actionmanager /usr/local/bin/actionmanager
ENV RUST_LOG=info
CMD ["actionmanager"]
