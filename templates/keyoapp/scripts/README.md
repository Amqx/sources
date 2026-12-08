## Updating Source Genres

For fetching/updating a keyoapp source's genres, run the following script from the repo root:
```sh
uv run --frozen templates/keyoapp/scripts/update_genres.py /path/to/filters.json base_url
```

For example, for updating Genz Toon:
```sh
uv run --frozen templates/keyoapp/scripts/update_genres.py sources/en.genztoons/res/filters.json https://genztoons.net
```

It reads the browse page of a KeyoappV2 site, or the search form of a KeyoappLivewire site.
