CREATE TABLE "AdresySlownik" (
    "id" SERIAL PRIMARY KEY,
    "Miejscowsc" VARCHAR(255) NOT NULL,
    "Ulica" VARCHAR(255) NOT NULL,
    "KodPocztowy" VARCHAR(255) NOT NULL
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
    "Typ" VARCHAR(255) NOT NULL,
    "LiczbaDob" INTEGER NOT NULL,
    "PoziomZnizki" INTEGER NOT NULL
);

CREATE TABLE "PrzecenyOkazjonalne" (
    "id" SERIAL PRIMARY KEY,
    "Typ" VARCHAR(255) NOT NULL,
    "LiczbaDob" INTEGER NOT NULL,
    "PoziomZnizki" INTEGER NOT NULL
);

CREATE TABLE "TypyPokoi" (
    "id" SERIAL PRIMARY KEY,
    "Typ" VARCHAR(255) NOT NULL,
    "StalaPrzecena" INTEGER NOT NULL,
    "PrzecenaOkazjonalna" INTEGER NOT NULL,
    CONSTRAINT "fk_TypyPokoi_StalaPrzecena_StalePrzeceny" FOREIGN KEY ("StalaPrzecena")
        REFERENCES "StalePrzeceny" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_TypyPokoi_PrzecenaOkazjonalna_PrzecenyOkazjonalne" FOREIGN KEY ("PrzecenaOkazjonalna")
        REFERENCES "PrzecenyOkazjonalne" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Pokoje" (
    "id" SERIAL PRIMARY KEY,
    "Typ" INTEGER NOT NULL,
    "Hotel" INTEGER NOT NULL,
    "CenaZaNoc" DOUBLE PRECISION NOT NULL,
    CONSTRAINT "fk_Pokoje_id_TypyPokoi" FOREIGN KEY ("Typ")
        REFERENCES "TypyPokoi" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Pokoje_Hotel_Hotele" FOREIGN KEY ("Hotel")
        REFERENCES "Hotele" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "UlgiZwWieku" (
    "Wiek" INTEGER PRIMARY KEY,
    "PoziomUlgi" INTEGER NOT NULL
);

CREATE TABLE "Permisje" (
    "id" SERIAL PRIMARY KEY,
    "Klient" INTEGER NOT NULL,
    "Pracownik" INTEGER NOT NULL,
    "ObslugaTechniczna" INTEGER NOT NULL,
    "Administacja" INTEGER NOT NULL
);

CREATE TABLE "Konto" (
    "id" SERIAL PRIMARY KEY,
    "Login" VARCHAR(255) UNIQUE NOT NULL,
    "PassHash" VARCHAR(255) NOT NULL,
    "Email" VARCHAR(255) UNIQUE NOT NULL,
    "Permisje" INTEGER NOT NULL,
    CONSTRAINT "fk_Konto_Permisje_Permisje" FOREIGN KEY ("Permisje")
        REFERENCES "Permisje" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Klient" (
    "id" SERIAL PRIMARY KEY,
    "Imie" VARCHAR(255) NOT NULL,
    "Nazwisko" VARCHAR(255) NOT NULL,
    "Wiek" INTEGER NOT NULL,
    "Adres" INTEGER NOT NULL,
    "PESEL" VARCHAR(255) NOT NULL,
    "IdKonta" INTEGER UNIQUE NOT NULL,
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
    "Stanowisko" INTEGER NOT NULL,
    "Imie" VARCHAR(255) NOT NULL,
    "Nazwisko" VARCHAR(255) NOT NULL,
    "Wiek" INTEGER NOT NULL,
    "DataUrodzenia" DATE NOT NULL,
    "Adres" INTEGER NOT NULL,
    "PESEL" VARCHAR(255) NOT NULL,
    "StawkaGodzinowa" DOUBLE PRECISION NOT NULL,
    "StawkaNadgodziny" DOUBLE PRECISION NOT NULL,
    "Premia" INTEGER NOT NULL,
    "IdKonta" INTEGER UNIQUE NOT NULL,
    CONSTRAINT "fk_Pracownik_Adres_Adresy_slownik" FOREIGN KEY ("Adres")
        REFERENCES "AdresySlownik" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk__id_Pracownik" FOREIGN KEY ("IdKonta")
        REFERENCES "Konto" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Rezerwacja" (
    "id" SERIAL PRIMARY KEY,
    "Pokoj" INTEGER NOT NULL,
    "Klient" INTEGER NOT NULL,
    "Start" DATE NOT NULL,
    "Finish" DATE NOT NULL,
    "Oplata" BOOLEAN DEFAULT FALSE,
    CONSTRAINT "fk_Rezerwacja_Pokoj_Pokoje" FOREIGN KEY ("Pokoj")
        REFERENCES "Pokoje" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Rezerwacja_Klient_Klient" FOREIGN KEY ("Klient")
        REFERENCES "Klient" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "chk_Rezerwacja_Daty" CHECK ("Finish" >= "Start")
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

CREATE OR REPLACE FUNCTION pokrycie_rezerwacji()
RETURNS TRIGGER AS $$
BEGIN
    IF EXISTS(SELECT 1 FROM "Rezerwacja" WHERE "Pokoj" = NEW."Pokoj" AND "Finish" > NEW."Start" AND "Start" < NEW."Finish" ) THEN
    RAISE EXCEPTION
        'Room % is already reserved between % and %', NEW."Pokoj", NEW."Start", NEW."Finish";
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_pokrycie_rezerwacji BEFORE INSERT ON "Rezerwacja"
FOR EACH ROW EXECUTE FUNCTION pokrycie_rezerwacji();

CREATE TRIGGER trigger_sprawdz_pesel_klient BEFORE INSERT ON "Klient"
FOR EACH ROW EXECUTE FUNCTION sprawdz_pesel();

CREATE TRIGGER trigger_sprawdz_pesel_pracownik BEFORE INSERT ON "Pracownik"
FOR EACH ROW EXECUTE FUNCTION sprawdz_pesel();


