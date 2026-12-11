export AWS_ACCESS_KEY_ID=admin
export AWS_SECRET_ACCESS_KEY=secret-dev-password
export S3_BUCKET=fshare
export S3_ENDPOINT=http://localhost:8333
export DATABASE_URL=postgres://fshare:fshare-password@localhost:5432/fshare-md
export DATA_DIR="./data"
sea-orm-cli migrate up && sea-orm-cli generate entity -o fshare-backend/src/db