FROM rust:latest AS builder
WORKDIR /usr/src/app

# Install GIT and essential packages
RUN apt-get update && apt-get install -y git
# Update PATH if necessary, usually not required
ENV PATH="${PATH}:/usr/bin" 
# Uncomment if git is not recognized
RUN git --version

# Remove cached files
RUN rm -rf /usr/local/cargo/registry
RUN rm -rf target

# Copy the source code
COPY . .

# Clean previous builds
RUN rm -rf /usr/local/cargo/registry
RUN cargo clean

# Verify Cargo can see the correct versions
RUN cargo search phf --limit 5
RUN cargo update 

# Build the application
RUN cargo build --release --verbose

# List files in release directory to confirm build output
RUN ls /usr/src/app/target/release/

# Use the same Rust image for the runtime environment
FROM rust:latest

COPY --from=builder /usr/src/app/target/release/backend /usr/local/bin/backend


# Ensure the executable permission for the app
RUN chmod +x /usr/local/bin/backend


# Set the command to run the app
CMD ["/usr/local/bin/backend"]
