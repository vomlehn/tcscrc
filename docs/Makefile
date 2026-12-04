# The HTML pages of tcscrc's documents, each made from the .rst file of
# its name beside it, and committed beside it.

.PHONY: all
all:	index.html tcscrc.html tcscrc-design.html catalogue.html

# The page the site gives at docs/, made from README.rst, which GitHub
# shows when the directory is browsed.
index.html: README.rst
	rst2html README.rst index.html

tcscrc.html: tcscrc.rst
	rst2html tcscrc.rst tcscrc.html

tcscrc-design.html: tcscrc-design.rst
	rst2html tcscrc-design.rst tcscrc-design.html

catalogue.html: catalogue.rst
	rst2html catalogue.rst catalogue.html

.PHONY: clean
clean:
	rm -f index.html tcscrc.html tcscrc-design.html catalogue.html
