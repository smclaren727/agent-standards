source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p data
printf 'x\n' > data/blob.bin
printf 'y\n' > gone.txt
git add -A
fx_commit - 2026-12-02T09:00:00+00:00 'chore: data'
rm data/blob.bin gone.txt
ln -s nowhere data/blob.bin
rm .agstd-version
