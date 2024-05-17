####################################################################################################
## Builder
####################################################################################################
FROM rust:latest AS builder

RUN rustup target add x86_64-unknown-linux-musl
RUN apt update && apt install -y musl-tools musl-dev  
#git
RUN update-ca-certificates

# Create appuser
ENV USER=app
ENV UID=10001

RUN adduser \
    --disabled-password \
    --gecos "" \
    --home "/nonexistent" \
    --shell "/sbin/nologin" \
    --no-create-home \
    --uid "${UID}" \
    "${USER}"


WORKDIR /app

COPY walter_db/src walter_db/src
COPY walter_db/Cargo* walter_db/.
COPY walter_util/src walter_util/src
COPY walter_util/Cargo* walter_util/.
COPY walter_api/src walter_api/src/
COPY walter_api/Cargo* walter_api/.

WORKDIR /app/walter_util
RUN cargo build --target x86_64-unknown-linux-musl --release

WORKDIR /app/walter_db
RUN cargo build --target x86_64-unknown-linux-musl --release

WORKDIR /app/walter_api
RUN cargo build --target x86_64-unknown-linux-musl --release

####################################################################################################
## Final image
####################################################################################################
FROM scratch

# Copy git binary
# COPY --from=builder /usr/bin/git /usr/bin/git

# Copy dependencies (example, adjust as needed)
# COPY --from=builder /usr/lib/libssl.so* /usr/lib/
# COPY --from=builder /usr/lib/libcrypto.so* /usr/lib/

# Set permissions
#RUN chmod +x /usr/bin/git

# Import from builder.
COPY --from=builder /etc/passwd /etc/passwd
COPY --from=builder /etc/group /etc/group

WORKDIR /app
#RUN chown -R admin:admin /app
# RUN chmod 755 /app

# Copy our build
COPY --from=builder /app/walter_api/target/x86_64-unknown-linux-musl/release/out ./
COPY --from=builder /app/walter_api/*.properties ./

# Use an unprivileged user.
USER app:app

# ENV PATH="${PATH}:/usr/bin:/usr/lib"

CMD ["/app/out"]
