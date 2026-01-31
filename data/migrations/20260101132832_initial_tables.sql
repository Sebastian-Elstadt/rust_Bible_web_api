CREATE TABLE translations (
    id SERIAL PRIMARY KEY,
    "name" TEXT NOT NULL,
    code TEXT NOT NULL,
    lang TEXT NOT NULL,
    created TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE books (
    id SERIAL PRIMARY KEY,
    seq SMALLINT NOT NULL,
    testament CHAR(2) NOT NULL DEFAULT 'ot' CHECK (testament IN ('ot', 'nt', 'ap'))
);

CREATE TABLE book_names (
    translation_id INT NOT NULL REFERENCES translations(id) ON DELETE CASCADE,
    book_id INT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    PRIMARY KEY (translation_id, book_id),

    "name" TEXT NOT NULL,
    abbrev TEXT NOT NULL
);

CREATE TABLE verses (
    translation_id INT NOT NULL REFERENCES translations(id) ON DELETE CASCADE,
    book_id INT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter SMALLINT NOT NULL CHECK (chapter >= 1),
    verse SMALLINT NOT NULL CHECK (verse >= 1),
    "text" TEXT NOT NULL,
    PRIMARY KEY (translation_id, book_id, chapter, verse),

    tsv TSVECTOR GENERATED ALWAYS AS (
        to_tsvector('simple', COALESCE("text", ''))
    ) STORED
);

CREATE INDEX idx_verses_translation_book_chapter
    ON verses (translation_id, book_id, chapter);

CREATE INDEX idx_verses_book_chapter_verse -- for cross-version lookup
    ON verses (book_id, chapter, verse);

CREATE INDEX idx_verses_fts 
    ON verses USING GIN(tsv);