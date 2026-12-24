# Where the tables come from

Merged on 2026-12-24, all names in lowercase:

- mime-db 1.54.0, `db.json` (licence below): types and extensions, including those of Apache httpd and nginx
- IANA Media Types registry, updated 2026-12-23: which types are registered or obsolete, and their replacements
- Debian media-types 13.0.0, `mime.types` (public information): more extensions
- compiled by hand: format names, notes, other names for a type, about 130 extensions the tables above
  lack or map only to a rare format, and which type comes first when an extension has several

`types.tsv`: type, status (`r` registered, `d` obsolete, `u` unregistered), extensions (usual one first),
usual type if this is another name for it, format name.
`extensions.tsv`: extension, types (best one first), note.
`type_notes.tsv`: type, note.

## mime-db licence

(The MIT License)

Copyright (c) 2014 Jonathan Ong <me@jongleberry.com>
Copyright (c) 2015-2022 Douglas Christopher Wilson <doug@somethingdoug.com>

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
'Software'), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED 'AS IS', WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
