# The crate's page, made from README.md, which crates.io shows: its
# index.html, committed beside it.

.PHONY: html
html: index.html

index.html: README.md
	pandoc --standalone --metadata pagetitle="tcscrc: the crate" \
		README.md -o index.html
