-- Add up migration script here
CREATE TABLE IF NOT EXISTS photos (
	id UUID NOT NULL,
	title VARCHAR(100) NOT NULL,
	url varchar(100) NOT NULL,
	description varchar(100) NULL,
    taken_dt DATETIME NOT NULL,
	CONSTRAINT NewTable_PK PRIMARY KEY (id)
)
ENGINE=InnoDB
DEFAULT CHARSET=utf8mb4;
