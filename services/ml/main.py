import os
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from dotenv import load_dotenv

load_dotenv()

from routes import trends, routes_planner, embeddings

app = FastAPI(title="neuro-navigator ml service", docs_url="/docs")

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)

app.include_router(trends.router, prefix="/trends")
app.include_router(routes_planner.router, prefix="/routes")
app.include_router(embeddings.router, prefix="/embeddings")


@app.get("/health")
def health():
    return {"status": "ok"}
