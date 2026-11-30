INSERT INTO "AdresySlownik" ("id", "Miejscowsc", "Ulica", "KodPocztowy") VALUES
(1, 'Warszawa', 'Marszałkowska 10/12', '00-100'),
(2, 'Warszawa', 'Aleje Jerozolimskie 45', '00-692'),
(3, 'Kraków', 'Floriańska 12', '31-021'),
(4, 'Kraków', 'Grodzka 8', '31-006'),
(5, 'Gdańsk', 'Długa 34', '80-831'),
(6, 'Gdańsk', 'Grunwaldzka 102', '80-244'),
(7, 'Wrocław', 'Rynek 15', '50-101'),
(8, 'Wrocław', 'Świdnicka 4', '50-068'),
(9, 'Poznań', 'Półwiejska 20', '61-888'),
(10, 'Poznań', 'Święty Marcin 55', '61-806'),
(11, 'Zakopane', 'Krupówki 1', '34-500'),
(12, 'Sopot', 'Bohaterów Monte Cassino 22', '81-759'),
(13, 'Katowice', 'Stawowa 5', '40-095'),
(14, 'Łódź', 'Piotrkowska 104', '90-004'),
(15, 'Szczecin', 'Wojska Polskiego 18', '70-470');
ALTER SEQUENCE "AdresySlownik_id_seq" RESTART WITH 16;


INSERT INTO "Hotele" ("id", "Adres") VALUES
(1, 1), -- Hotel Grand Warszawa
(2, 3), -- Hotel Royal Kraków
(3, 5), -- Hotel Baltic Gdańsk
(4, 7), -- Hotel Silesia Wrocław
(5, 11);-- Hotel Resort Zakopane
ALTER SEQUENCE "Hotele_id_seq" RESTART WITH 6;


INSERT INTO "StalePrzeceny" ("id", "Typ", "LiczbaDob", "PoziomZnizki") VALUES
(1, 'Brak zniżki', 0, 0),
(2, 'Pobyt Tygodniowy', 7, 10),
(3, 'Pobyt Dwutygodniowy', 14, 20),
(4, 'Długoterminowy VIP', 30, 30);
ALTER SEQUENCE "StalePrzeceny_id_seq" RESTART WITH 5;


INSERT INTO "PrzecenyOkazjonalne" ("id", "Typ", "LiczbaDob", "PoziomZnizki") VALUES
(1, 'Brak promocyjnej', 0, 0),
(2, 'Promocja Weekendowa', 2, 5),
(3, 'Oferta Wakacyjna', 5, 12),
(4, 'Promocja Świąteczna', 3, 15),
(5, 'Oferta Last Minute', 1, 25);
ALTER SEQUENCE "PrzecenyOkazjonalne_id_seq" RESTART WITH 6;


INSERT INTO "TypyPokoi" ("id", "Typ", "StalaPrzecena", "PrzecenaOkazjonalna") VALUES
(1, 'Standard Single (1-osobowy)', 1, 1),
(2, 'Standard Double (2-osobowy)', 2, 2),
(3, 'Deluxe King', 2, 3),
(4, 'Apartament Rodzinny', 3, 3),
(5, 'Apartament Prezydencki', 4, 4);
ALTER SEQUENCE "TypyPokoi_id_seq" RESTART WITH 6;


INSERT INTO "Pokoje" ("id", "Typ", "Hotel", "CenaZaNoc") VALUES
-- Hotel 1 (Warszawa)
(1, 1, 1, 220.00),
(2, 1, 1, 220.00),
(3, 2, 1, 350.00),
(4, 3, 1, 500.00),
(5, 5, 1, 1200.00),
-- Hotel 2 (Kraków)
(6, 1, 2, 190.00),
(7, 2, 2, 310.00),
(8, 2, 2, 310.00),
(9, 4, 2, 650.00),
-- Hotel 3 (Gdańsk)
(10, 1, 3, 200.00),
(11, 2, 3, 330.00),
(12, 3, 3, 480.00),
-- Hotel 4 (Wrocław)
(13, 1, 4, 180.00),
(14, 2, 4, 290.00),
(15, 4, 4, 580.00),
-- Hotel 5 (Zakopane)
(16, 2, 5, 400.00),
(17, 3, 5, 600.00),
(18, 4, 5, 850.00);
ALTER SEQUENCE "Pokoje_id_seq" RESTART WITH 19;


INSERT INTO "UlgiZwWieku" ("Wiek", "PoziomUlgi") VALUES
(18, 0),   -- Dorosły podstawowy
(26, 10),  -- Zniżka studencka
(60, 15),  -- Senior 60+
(70, 25);  -- Senior 70+


INSERT INTO "Permisje" ("id", "Klient", "Pracownik", "ObslugaTechniczna", "Administacja") VALUES
-- Permisje dla kont klienckich (1-10)
(1, 1, 0, 0, 0),
(2, 1, 0, 0, 0),
(3, 1, 0, 0, 0),
(4, 1, 0, 0, 0),
(5, 1, 0, 0, 0),
(6, 1, 0, 0, 0),
(7, 1, 0, 0, 0),
(8, 1, 0, 0, 0),
(9, 1, 0, 0, 0),
(10, 1, 0, 0, 0),
-- Permisje dla pracowników (11-15)
(11, 0, 1, 0, 1), -- Admin
(12, 0, 1, 0, 0), -- Recepcja
(13, 0, 1, 1, 0), -- Serwis / Tech
(14, 0, 1, 0, 1), -- Manager / Admin
(15, 0, 1, 0, 0); -- Recepcja
ALTER SEQUENCE "Permisje_id_seq" RESTART WITH 16;


INSERT INTO "Osoba" ("id", "Imie", "Nazwisko", "PESEL", "DataUrodzenia", "Adres") VALUES
-- Klienci (1-10)
(1, 'Jan', 'Kowalski', '98010112345', '1998-01-01', 2),
(2, 'Anna', 'Nowak', '05221054321', '2005-10-10', 4),
(3, 'Piotr', 'Wiśniewski', '64031598765', '1964-03-15', 6),
(4, 'Magdalena', 'Wójcik', '97072011223', '1997-07-20', 8),
(5, 'Tomasz', 'Kamiński', '54090944556', '1954-09-09', 9),
(6, 'Karolina', 'Lewandowska', '04210233445', '2004-01-02', 10),
(7, 'Michał', 'Zieliński', '96113066778', '1996-11-30', 12),
(8, 'Ewa', 'Szymańska', '62040588990', '1962-04-05', 13),
(9, 'Grzegorz', 'Woźniak', '03281211234', '2003-12-28', 14),
(10, 'Agnieszka', 'Kozłowska', '95021855667', '1995-02-18', 15),

-- Pracownicy (11-15)
(11, 'Marek', 'Dąbrowski', '82031511111', '1982-03-15', 1),
(12, 'Katarzyna', 'Jankowska', '95072222222', '1995-07-22', 3),
(13, 'Andrzej', 'Wojciechowski', '74110533333', '1974-11-05', 5),
(14, 'Paulina', 'Mazur', '86013044444', '1986-01-30', 7),
(15, 'Tomasz', 'Krawczyk', '99091255555', '1999-09-12', 11);
ALTER SEQUENCE "Osoba_id_seq" RESTART WITH 16;


INSERT INTO "Konto" ("id", "Osoba", "Login", "PassHash", "Email", "Permisje") VALUES
(1, 1, 'j.kowalski', '10001', 'jan.kowalski@email.com', 1),
(2, 2, 'a.nowak', '10002', 'anna.nowak@email.com', 2),
(3, 3, 'p.wisniewski', '10003', 'piotr.wisniewski@email.com', 3),
(4, 4, 'm.wojcik', '10004', 'magda.wojcik@email.com', 4),
(5, 5, 't.kaminski', '10005', 'tomasz.kaminski@email.com', 5),
(6, 6, 'k.lewandowska', '10006', 'karolina.l@email.com', 6),
(7, 7, 'm.zielinski', '10007', 'm.zielinski@email.com', 7),
(8, 8, 'e.szymanska', '10008', 'ewa.szymanska@email.com', 8),
(9, 9, 'g.wozniak', '10009', 'grzegorz.w@email.com', 9),
(10, 10, 'a.kozlowska', '10010', 'agnieszka.k@email.com', 10),
(11, 11, 'admin_warszawa', '99001', 'admin.warszawa@hotel.com', 11),
(12, 12, 'recepcja_krakow', '99002', 'recepcja.krakow@hotel.com', 12),
(13, 13, 'tech_gdansk', '99003', 'serwis.gdansk@hotel.com', 13),
(14, 14, 'manager_wroclaw', '99004', 'manager.wroclaw@hotel.com', 14),
(15, 15, 'recepcja_zakopane', '99005', 'recepcja.zakopane@hotel.com', 15);
ALTER SEQUENCE "Konto_id_seq" RESTART WITH 16;


INSERT INTO "Klient" ("Osoba") VALUES
(1),
(2),
(3),
(4),
(5),
(6),
(7),
(8),
(9),
(10);


INSERT INTO "Pracownik" ("Osoba", "Stanowisko", "StawkaGodzinowa", "StawkaNadgodziny", "Premia") VALUES
(11, 1, 55.00, 80.00, 1200),
(12, 2, 32.50, 48.00, 400),
(13, 3, 40.00, 60.00, 600),
(14, 1, 52.00, 75.00, 1000),
(15, 2, 30.00, 45.00, 300);


INSERT INTO "Rezerwacja" ("id", "Pokoj", "Osoba", "Start", "Finish", "Oplata") VALUES
(1, 1, 1, '2026-05-01', '2026-05-05', TRUE),
(2, 1, 2, '2026-06-10', '2026-06-17', TRUE),
(3, 1, 3, '2026-07-01', '2026-07-15', FALSE),

(4, 2, 4, '2026-05-20', '2026-05-22', TRUE),
(5, 2, 5, '2026-08-01', '2026-08-10', FALSE),

(6, 3, 6, '2026-06-01', '2026-06-04', TRUE),
(7, 3, 7, '2026-09-12', '2026-09-18', FALSE),

(8, 4, 8, '2026-05-15', '2026-05-18', TRUE),
(9, 4, 9, '2026-10-01', '2026-10-07', FALSE),

(10, 5, 10, '2026-06-20', '2026-06-25', TRUE),
(11, 5, 1, '2026-07-10', '2026-07-20', TRUE),

(12, 6, 2, '2026-11-01', '2026-11-03', FALSE),
(13, 6, 3, '2026-12-22', '2026-12-28', FALSE),

(14, 7, 4, '2026-08-15', '2026-08-22', TRUE),
(15, 8, 5, '2026-11-10', '2026-11-15', FALSE);
ALTER SEQUENCE "Rezerwacja_id_seq" RESTART WITH 16;

INSERT INTO "RezerwacjaOsoba" ("Rezerwacja", "Osoba") VALUES
(1, 4),
(1, 5),
(2, 6),
(3, 7),
(3, 8),
(4, 9),
(5, 1),
(5, 2),
(6, 3),
(7, 4),
(7, 5),
(8, 6),
(10, 7),
(10, 8),
(12, 9),
(15, 10),
(15, 1);
