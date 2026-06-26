# Lumel Assessment API

This is a backend mock API built in Rust using [Axum](https://github.com/tokio-rs/axum) for managing reservations and inventory. It fulfills the assessment requirements by implementing a thread-safe, in-memory data store with concurrency handling.

## Features
- **In-Memory Thread-Safe State**: Safely handles concurrent requests using `Arc<RwLock<AppState>>`.
- **Swagger Documentation**: Interactive API documentation generated automatically with `utoipa`.
- **Robust Error Handling**: Clean mapping of domain errors (e.g., InventoryFull, NotAllowed) to standardized HTTP status codes and JSON responses.

## Getting Started

### Running the Server
Run the following command in the root directory:

```bash
cargo run
```

The server will start locally at `http://127.0.0.1:3000`.

## Swagger UI Documentation
Once the server is running, you can explore and test all endpoints via the interactive Swagger UI:
👉 **[http://127.0.0.1:3000/swagger-ui](http://127.0.0.1:3000/swagger-ui)**

## Endpoints Summary

- `POST /inventory` - Set the total available inventory (simulates an admin action).
- `POST /reserve` - Reserve an item. If inventory is 0, adds the user to a waitlist.
- `POST /status` - Retrieve the current available inventory and waitlist size.
