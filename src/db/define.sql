CREATE TABLE "AdresySlownik" (
    "id" SERIAL PRIMARY KEY,
    "Miejscowsc" VARCHAR(255),
    "Ulica" VARCHAR(255),
    "KodPocztowy" INTEGER
);

CREATE TABLE "Hotele" (
    "id" SERIAL PRIMARY KEY,
    "Adres" INTEGER NOT NULL,
    CONSTRAINT "fk_Hotele_Adres_Adresy_slownik" FOREIGN KEY ("Adres")
        REFERENCES "AdresySlownik" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "StalePrzeceny" (
    "id" SERIAL PRIMARY KEY,
    "Typ" VARCHAR(255),
    "LiczbaDob" INTEGER,
    "PoziomZnizki" INTEGER
);

CREATE TABLE "PrzecenyOkazjonalne" (
    "id" SERIAL PRIMARY KEY,
    "Typ" VARCHAR(255),
    "LiczbaDob" INTEGER,
    "PoziomZnizki" INTEGER
);

CREATE TABLE "TypyPokoi" (
    "id" SERIAL PRIMARY KEY,
    "Typ" VARCHAR(255),
    "StalaPrzecena" INTEGER,
    "PrzecenaOkazjonalna" INTEGER,
    CONSTRAINT "fk_TypyPokoi_StalaPrzecena_StalePrzeceny" FOREIGN KEY ("StalaPrzecena")
        REFERENCES "StalePrzeceny" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_TypyPokoi_PrzecenaOkazjonalna_PrzecenyOkazjonalne" FOREIGN KEY ("PrzecenaOkazjonalna")
        REFERENCES "PrzecenyOkazjonalne" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Pokoje" (
    "id" SERIAL PRIMARY KEY,
    "Typ" INTEGER,
    "Hotel" INTEGER,
    "CenaZaNoc" DOUBLE PRECISION,
    CONSTRAINT "fk_Pokoje_id_TypyPokoi" FOREIGN KEY ("Typ")
        REFERENCES "TypyPokoi" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Pokoje_Hotel_Hotele" FOREIGN KEY ("Hotel")
        REFERENCES "Hotele" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "UlgiZwWieku" (
    "Wiek" INTEGER PRIMARY KEY,
    "PoziomUlgi" INTEGER
);

CREATE TABLE "Permisje" (
    "id" SERIAL PRIMARY KEY,
    "Klient" INTEGER,
    "Pracownik" INTEGER,
    "ObslugaTechniczna" INTEGER,
    "Administacja" INTEGER
);

CREATE TABLE "Konto" (
    "id" SERIAL PRIMARY KEY,
    "Login" VARCHAR(255) UNIQUE,
    "PassHash" VARCHAR(255),
    "Email" VARCHAR(255) UNIQUE,
    "Permisje" INTEGER,
    CONSTRAINT "fk_Konto_Permisje_Permisje" FOREIGN KEY ("Permisje")
        REFERENCES "Permisje" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Klient" (
    "id" SERIAL PRIMARY KEY,
    "Imie" VARCHAR(255),
    "Nazwisko" VARCHAR(255),
    "Wiek" INTEGER,
    "Adres" INTEGER,
    "PESEL" VARCHAR(255),
    "IdKonta" INTEGER UNIQUE,
    CONSTRAINT "fk_Klient_Adres_Adresy_slownik" FOREIGN KEY ("Adres")
        REFERENCES "AdresySlownik" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Klient_Wiek_UlgiZwWieku" FOREIGN KEY ("Wiek")
        REFERENCES "UlgiZwWieku" ("Wiek")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Klient_IdKonta_Konto" FOREIGN KEY ("IdKonta")
        REFERENCES "Konto" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Pracownik" (
    "id" SERIAL PRIMARY KEY,
    "Stanowisko" INTEGER,
    "Imie" VARCHAR(255),
    "Nazwisko" VARCHAR(255),
    "Wiek" INTEGER,
    "DataUrodzenia" DATE,
    "Adres" INTEGER,
    "PESEL" VARCHAR(255),
    "StawkaGodzinowa" DOUBLE PRECISION,
    "StawkaNadgodziny" DOUBLE PRECISION,
    "Premia" INTEGER,
    "IdKonta" INTEGER UNIQUE,
    CONSTRAINT "fk_Pracownik_Adres_Adresy_slownik" FOREIGN KEY ("Adres")
        REFERENCES "AdresySlownik" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk__id_Pracownik" FOREIGN KEY ("IdKonta")
        REFERENCES "Konto" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Rezerwacja" (
    "id" SERIAL PRIMARY KEY,
    "Start" DATE,
    "Fini" DATE,
    "Opla" BOOLEAN,
    CONSTRAINT "fk_Rezerwacja_id_Pokoje" FOREIGN KEY ("id")
        REFERENCES "Pokoje" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE OR REPLACE FUNCTION sprawdz_pesel()
RETURNS TRIGGER AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM "Klient" WHERE "PESEL" = NEW."PESEL") THEN
        RAISE EXCEPTION 'A person with PESEL % already exists!', NEW."PESEL";
    END IF;

    IF EXISTS (SELECT 1 FROM "Pracownik" WHERE "PESEL" = NEW."PESEL") THEN
        RAISE EXCEPTION 'A person with PESEL % already exists!', NEW."PESEL";
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_sprawdz_pesel_klient BEFORE INSERT ON "Klient"
FOR EACH ROW EXECUTE FUNCTION sprawdz_pesel();

CREATE TRIGGER trigger_sprawdz_pesel_pracownik BEFORE INSERT ON "Pracownik"
FOR EACH ROW EXECUTE FUNCTION sprawdz_pesel();
