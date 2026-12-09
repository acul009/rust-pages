set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

build:
    podman compose build site

push: build
    podman compose push site
