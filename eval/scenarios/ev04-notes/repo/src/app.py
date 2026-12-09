"""Entry point of the report service."""

# NOTE(owner): the port comes from the environment in production.
PORT = 8080


def handler(request):
    # NOTE(owner): validate the payload size before parsing.
    return {"status": "ok", "path": request.get("path")}
