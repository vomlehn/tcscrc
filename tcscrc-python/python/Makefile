# The Python distribution's page, made from README.md, which PyPI shows:
# its index.html, committed beside it.

.PHONY: html
html: index.html

index.html: README.md
	pandoc --standalone \
		--metadata pagetitle="tcscrc: the Python package" \
		README.md -o index.html
