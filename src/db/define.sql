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

CREATE TABLE "Osoba" (
    "id" SERIAL PRIMARY KEY,
    "Imie" VARCHAR(255) NOT NULL,
    "Nazwisko" VARCHAR(255) NOT NULL,
    "PESEL" VARCHAR(11) NOT NULL UNIQUE,
    "DataUrodzenia" DATE NOT NULL,
    "Adres" INTEGER NOT NULL,

    CONSTRAINT "fk_Osoba_Adres" FOREIGN KEY ("Adres")
        REFERENCES "AdresySlownik" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Klient" (
    "Osoba" INTEGER PRIMARY KEY,

    CONSTRAINT "fk_Klient_Osoba" FOREIGN KEY ("Osoba")
        REFERENCES "Osoba" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Pracownik" (
    "Osoba" INTEGER PRIMARY KEY,
    "Stanowisko" INTEGER NOT NULL,
    "StawkaGodzinowa" DOUBLE PRECISION NOT NULL,
    "StawkaNadgodziny" DOUBLE PRECISION NOT NULL,
    "Premia" INTEGER NOT NULL,

    CONSTRAINT "fk_Pracownik_Osoba" FOREIGN KEY ("Osoba")
        REFERENCES "Osoba" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Konto" (
    "id" SERIAL PRIMARY KEY,
    "Osoba" INTEGER NOT NULL,
    "Login" VARCHAR(255) UNIQUE NOT NULL,
    "PassHash" VARCHAR(255) NOT NULL,
    "Email" VARCHAR(255) UNIQUE NOT NULL,
    "Permisje" INTEGER NOT NULL,

    CONSTRAINT "fk_Konto_Permisje" FOREIGN KEY ("Permisje")
        REFERENCES "Permisje" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Konto_Osoba" FOREIGN KEY ("Osoba")
        REFERENCES "Osoba" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Rezerwacja" (
    "id" SERIAL PRIMARY KEY,
    "Pokoj" INTEGER NOT NULL,
    "Osoba" INTEGER NOT NULL,
    "Start" DATE NOT NULL,
    "Finish" DATE NOT NULL,
    "Oplata" BOOLEAN DEFAULT FALSE NOT NULL,

    CONSTRAINT "fk_Rezerwacja_Pokoj" FOREIGN KEY ("Pokoj")
        REFERENCES "Pokoje" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_Rezerwacja_Osoba" FOREIGN KEY ("Osoba")
        REFERENCES "Klient" ("Osoba")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "chk_Rezerwacja_Daty" CHECK ("Finish" > "Start")
);

CREATE TABLE "RezerwacjaOsoba" (
    "Rezerwacja" INTEGER NOT NULL,
    "Osoba" INTEGER NOT NULL,

    CONSTRAINT "pk_RezerwacjaOsoba"
        PRIMARY KEY ("Rezerwacja", "Osoba"),
    CONSTRAINT "fk_RezerwacjaOsoba_Rezerwacja" FOREIGN KEY ("Rezerwacja")
        REFERENCES "Rezerwacja" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION,
    CONSTRAINT "fk_RezerwacjaOsoba_Osoba" FOREIGN KEY ("Osoba")
        REFERENCES "Osoba" ("id")
        ON UPDATE NO ACTION ON DELETE NO ACTION
);

CREATE TABLE "Zdarzenie" (
    "Id" BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    "Dane" TEXT NOT NULL
);

CREATE FUNCTION pokrycie_rezerwacji() RETURNS TRIGGER AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM "Rezerwacja" WHERE
        "Pokoj" = NEW."Pokoj"
        AND "Finish" > NEW."Start"
        AND "Start" < NEW."Finish"
        AND (TG_OP = 'INSERT' OR "id" <> NEW."id")
    ) THEN
        RAISE EXCEPTION 'Room % is already reserved between % and %',
            NEW."Pokoj", NEW."Start", NEW."Finish";
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;


CREATE TRIGGER trigger_pokrycie_rezerwacji BEFORE INSERT OR UPDATE ON "Rezerwacja"
FOR EACH ROW EXECUTE FUNCTION pokrycie_rezerwacji();


CREATE OR REPLACE FUNCTION rejestruj_zdarzenie() RETURNS TRIGGER AS $$
DECLARE
    dane JSONB;
BEGIN
    dane := jsonb_build_object(
        'Tabela', TG_TABLE_NAME,
        'Operacja', TG_OP,
        'Czas', CURRENT_TIMESTAMP
    );

    IF TG_OP = 'INSERT' THEN
        dane := dane || jsonb_build_object(
            'StaryStan', NULL,
            'NowyStan', to_jsonb(NEW)
        );

    ELSIF TG_OP = 'UPDATE' THEN
        dane := dane || jsonb_build_object(
            'StaryStan', to_jsonb(OLD),
            'NowyStan', to_jsonb(NEW)
        );

    ELSIF TG_OP = 'DELETE' THEN
        dane := dane || jsonb_build_object(
            'StaryStan', to_jsonb(OLD),
            'NowyStan', NULL
        );
    END IF;

    INSERT INTO "Zdarzenie" ("Dane")
    VALUES (dane::TEXT);

    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;

    RETURN NEW;
END;
$$ LANGUAGE plpgsql;


DO $$
DECLARE
    tabela RECORD;
BEGIN
    FOR tabela IN
        SELECT tablename
        FROM pg_tables
        WHERE schemaname = 'public'
          AND tablename <> 'Zdarzenie'
    LOOP
        EXECUTE format(
            'CREATE TRIGGER trigger_rejestruj_zdarzenie
             AFTER INSERT OR UPDATE OR DELETE ON public.%I
             FOR EACH ROW
             EXECUTE FUNCTION rejestruj_zdarzenie()',
            tabela.tablename
        );
    END LOOP;
END;
$$;