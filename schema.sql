--
-- PostgreSQL database dump
--

-- Dumped from database version 16.4 (Debian 16.4-1.pgdg110+2)
-- Dumped by pg_dump version 16.4 (Debian 16.4-1.pgdg110+2)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Name: tiger; Type: SCHEMA; Schema: -; Owner: agribridge_user
--

CREATE SCHEMA tiger;


ALTER SCHEMA tiger OWNER TO agribridge_user;

--
-- Name: tiger_data; Type: SCHEMA; Schema: -; Owner: agribridge_user
--

CREATE SCHEMA tiger_data;


ALTER SCHEMA tiger_data OWNER TO agribridge_user;

--
-- Name: topology; Type: SCHEMA; Schema: -; Owner: agribridge_user
--

CREATE SCHEMA topology;


ALTER SCHEMA topology OWNER TO agribridge_user;

--
-- Name: SCHEMA topology; Type: COMMENT; Schema: -; Owner: agribridge_user
--

COMMENT ON SCHEMA topology IS 'PostGIS Topology schema';


--
-- Name: fuzzystrmatch; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS fuzzystrmatch WITH SCHEMA public;


--
-- Name: EXTENSION fuzzystrmatch; Type: COMMENT; Schema: -; Owner: 
--

COMMENT ON EXTENSION fuzzystrmatch IS 'determine similarities and distance between strings';


--
-- Name: postgis; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS postgis WITH SCHEMA public;


--
-- Name: EXTENSION postgis; Type: COMMENT; Schema: -; Owner: 
--

COMMENT ON EXTENSION postgis IS 'PostGIS geometry and geography spatial types and functions';


--
-- Name: postgis_tiger_geocoder; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS postgis_tiger_geocoder WITH SCHEMA tiger;


--
-- Name: EXTENSION postgis_tiger_geocoder; Type: COMMENT; Schema: -; Owner: 
--

COMMENT ON EXTENSION postgis_tiger_geocoder IS 'PostGIS tiger geocoder and reverse geocoder';


--
-- Name: postgis_topology; Type: EXTENSION; Schema: -; Owner: -
--

CREATE EXTENSION IF NOT EXISTS postgis_topology WITH SCHEMA topology;


--
-- Name: EXTENSION postgis_topology; Type: COMMENT; Schema: -; Owner: 
--

COMMENT ON EXTENSION postgis_topology IS 'PostGIS topology spatial types and functions';


SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: audit_log; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.audit_log (
    id bigint NOT NULL,
    admin_id uuid NOT NULL,
    action text NOT NULL,
    price_id uuid NOT NULL,
    old_paise bigint,
    new_paise bigint NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);


ALTER TABLE public.audit_log OWNER TO agribridge_user;

--
-- Name: audit_log_id_seq; Type: SEQUENCE; Schema: public; Owner: agribridge_user
--

CREATE SEQUENCE public.audit_log_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


ALTER SEQUENCE public.audit_log_id_seq OWNER TO agribridge_user;

--
-- Name: audit_log_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: agribridge_user
--

ALTER SEQUENCE public.audit_log_id_seq OWNED BY public.audit_log.id;


--
-- Name: commodities; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.commodities (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name_en text NOT NULL,
    name_ta text NOT NULL,
    agmarknet_code text,
    icon text,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT commodities_name_en_check CHECK ((length(TRIM(BOTH FROM name_en)) > 0)),
    CONSTRAINT commodities_name_ta_check CHECK ((length(TRIM(BOTH FROM name_ta)) > 0))
);


ALTER TABLE public.commodities OWNER TO agribridge_user;

--
-- Name: demands; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.demands (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    buyer_id uuid NOT NULL,
    commodity_id uuid NOT NULL,
    qty_min_kg integer NOT NULL,
    qty_max_kg integer NOT NULL,
    offer_paise bigint,
    needed_by date NOT NULL,
    status text DEFAULT 'open'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT demands_check CHECK (((qty_min_kg > 0) AND (qty_min_kg <= qty_max_kg) AND (qty_max_kg <= 1000000))),
    CONSTRAINT demands_offer_paise_check CHECK (((offer_paise IS NULL) OR (offer_paise > 0))),
    CONSTRAINT demands_status_check CHECK ((status = ANY (ARRAY['open'::text, 'matched'::text, 'closed'::text, 'withdrawn'::text])))
);


ALTER TABLE public.demands OWNER TO agribridge_user;

--
-- Name: ingest_runs; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.ingest_runs (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    source text NOT NULL,
    started_at timestamp with time zone DEFAULT now() NOT NULL,
    finished_at timestamp with time zone,
    counts jsonb DEFAULT '{}'::jsonb NOT NULL,
    errors jsonb DEFAULT '[]'::jsonb NOT NULL
);


ALTER TABLE public.ingest_runs OWNER TO agribridge_user;

--
-- Name: interests; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.interests (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    listing_id uuid NOT NULL,
    demand_id uuid NOT NULL,
    initiated_by text NOT NULL,
    farmer_accepted_at timestamp with time zone,
    buyer_accepted_at timestamp with time zone,
    status text DEFAULT 'pending'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT interests_initiated_by_check CHECK ((initiated_by = ANY (ARRAY['farmer'::text, 'buyer'::text]))),
    CONSTRAINT interests_status_check CHECK ((status = ANY (ARRAY['pending'::text, 'accepted'::text, 'declined'::text])))
);


ALTER TABLE public.interests OWNER TO agribridge_user;

--
-- Name: listings; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.listings (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    farmer_id uuid NOT NULL,
    commodity_id uuid NOT NULL,
    quantity_kg integer NOT NULL,
    village text NOT NULL,
    harvest_date date NOT NULL,
    asking_paise bigint,
    status text DEFAULT 'open'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    transport_mode text,
    vehicle_type text,
    transport_paise bigint,
    CONSTRAINT listings_asking_paise_check CHECK (((asking_paise IS NULL) OR (asking_paise > 0))),
    CONSTRAINT listings_quantity_kg_check CHECK (((quantity_kg > 0) AND (quantity_kg <= 1000000))),
    CONSTRAINT listings_status_check CHECK ((status = ANY (ARRAY['draft'::text, 'open'::text, 'matched'::text, 'sold'::text, 'withdrawn'::text]))),
    CONSTRAINT listings_transport_mode_check CHECK ((transport_mode = ANY (ARRAY['farmer_delivers'::text, 'buyer_pickup'::text]))),
    CONSTRAINT listings_transport_paise_check CHECK ((transport_paise >= 0)),
    CONSTRAINT listings_village_check CHECK ((length(TRIM(BOTH FROM village)) > 0))
);


ALTER TABLE public.listings OWNER TO agribridge_user;

--
-- Name: markets; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.markets (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name_en text NOT NULL,
    name_ta text NOT NULL,
    state text NOT NULL,
    district text NOT NULL,
    location public.geography(Point,4326),
    fee_bps integer DEFAULT 0 NOT NULL,
    agmarknet_code text,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT markets_fee_bps_check CHECK ((fee_bps >= 0))
);


ALTER TABLE public.markets OWNER TO agribridge_user;

--
-- Name: price_observations; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.price_observations (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    market_id uuid NOT NULL,
    commodity_id uuid NOT NULL,
    variety_id uuid,
    grade text NOT NULL,
    price_date date NOT NULL,
    min_paise bigint NOT NULL,
    modal_paise bigint NOT NULL,
    max_paise bigint NOT NULL,
    source text NOT NULL,
    ingest_run_id uuid,
    status text DEFAULT 'pending'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT price_observations_check CHECK ((min_paise <= modal_paise)),
    CONSTRAINT price_observations_check1 CHECK ((modal_paise <= max_paise)),
    CONSTRAINT price_observations_max_paise_check CHECK ((max_paise <= 100000000)),
    CONSTRAINT price_observations_min_paise_check CHECK ((min_paise > 0))
);


ALTER TABLE public.price_observations OWNER TO agribridge_user;

--
-- Name: quarantined_rows; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.quarantined_rows (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    ingest_run_id uuid NOT NULL,
    raw_row jsonb NOT NULL,
    reason text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);


ALTER TABLE public.quarantined_rows OWNER TO agribridge_user;

--
-- Name: user_sessions; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.user_sessions (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    user_id uuid NOT NULL,
    token_hash text NOT NULL,
    expires_at timestamp with time zone NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL
);


ALTER TABLE public.user_sessions OWNER TO agribridge_user;

--
-- Name: users; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.users (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    name text NOT NULL,
    phone text NOT NULL,
    role text NOT NULL,
    language text DEFAULT 'ta'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    password_hash text,
    CONSTRAINT users_language_check CHECK ((language = ANY (ARRAY['ta'::text, 'en'::text]))),
    CONSTRAINT users_name_check CHECK ((length(TRIM(BOTH FROM name)) > 0)),
    CONSTRAINT users_role_check CHECK ((role = ANY (ARRAY['farmer'::text, 'buyer'::text, 'admin'::text])))
);


ALTER TABLE public.users OWNER TO agribridge_user;

--
-- Name: varieties; Type: TABLE; Schema: public; Owner: agribridge_user
--

CREATE TABLE public.varieties (
    id uuid DEFAULT gen_random_uuid() NOT NULL,
    commodity_id uuid NOT NULL,
    name_en text NOT NULL,
    name_ta text NOT NULL,
    agmarknet_code text,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    CONSTRAINT varieties_name_en_check CHECK ((length(TRIM(BOTH FROM name_en)) > 0)),
    CONSTRAINT varieties_name_ta_check CHECK ((length(TRIM(BOTH FROM name_ta)) > 0))
);


ALTER TABLE public.varieties OWNER TO agribridge_user;

--
-- Name: audit_log id; Type: DEFAULT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.audit_log ALTER COLUMN id SET DEFAULT nextval('public.audit_log_id_seq'::regclass);


--
-- Name: audit_log audit_log_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.audit_log
    ADD CONSTRAINT audit_log_pkey PRIMARY KEY (id);


--
-- Name: commodities commodities_agmarknet_code_key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.commodities
    ADD CONSTRAINT commodities_agmarknet_code_key UNIQUE (agmarknet_code);


--
-- Name: commodities commodities_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.commodities
    ADD CONSTRAINT commodities_pkey PRIMARY KEY (id);


--
-- Name: demands demands_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.demands
    ADD CONSTRAINT demands_pkey PRIMARY KEY (id);


--
-- Name: ingest_runs ingest_runs_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.ingest_runs
    ADD CONSTRAINT ingest_runs_pkey PRIMARY KEY (id);


--
-- Name: interests interests_listing_id_demand_id_key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.interests
    ADD CONSTRAINT interests_listing_id_demand_id_key UNIQUE (listing_id, demand_id);


--
-- Name: interests interests_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.interests
    ADD CONSTRAINT interests_pkey PRIMARY KEY (id);


--
-- Name: listings listings_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.listings
    ADD CONSTRAINT listings_pkey PRIMARY KEY (id);


--
-- Name: markets markets_agmarknet_code_key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.markets
    ADD CONSTRAINT markets_agmarknet_code_key UNIQUE (agmarknet_code);


--
-- Name: markets markets_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.markets
    ADD CONSTRAINT markets_pkey PRIMARY KEY (id);


--
-- Name: price_observations price_observations_market_id_commodity_id_variety_id_grade__key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.price_observations
    ADD CONSTRAINT price_observations_market_id_commodity_id_variety_id_grade__key UNIQUE NULLS NOT DISTINCT (market_id, commodity_id, variety_id, grade, price_date, source);


--
-- Name: price_observations price_observations_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.price_observations
    ADD CONSTRAINT price_observations_pkey PRIMARY KEY (id);


--
-- Name: quarantined_rows quarantined_rows_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.quarantined_rows
    ADD CONSTRAINT quarantined_rows_pkey PRIMARY KEY (id);


--
-- Name: user_sessions user_sessions_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.user_sessions
    ADD CONSTRAINT user_sessions_pkey PRIMARY KEY (id);


--
-- Name: user_sessions user_sessions_token_hash_key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.user_sessions
    ADD CONSTRAINT user_sessions_token_hash_key UNIQUE (token_hash);


--
-- Name: users users_phone_key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_phone_key UNIQUE (phone);


--
-- Name: users users_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (id);


--
-- Name: varieties varieties_agmarknet_code_key; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.varieties
    ADD CONSTRAINT varieties_agmarknet_code_key UNIQUE (agmarknet_code);


--
-- Name: varieties varieties_pkey; Type: CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.varieties
    ADD CONSTRAINT varieties_pkey PRIMARY KEY (id);


--
-- Name: demands_buyer_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX demands_buyer_idx ON public.demands USING btree (buyer_id);


--
-- Name: demands_commodity_status_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX demands_commodity_status_idx ON public.demands USING btree (commodity_id, status);


--
-- Name: idx_user_sessions_expires_at; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX idx_user_sessions_expires_at ON public.user_sessions USING btree (expires_at);


--
-- Name: idx_user_sessions_user_id; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX idx_user_sessions_user_id ON public.user_sessions USING btree (user_id);


--
-- Name: interests_demand_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX interests_demand_idx ON public.interests USING btree (demand_id);


--
-- Name: interests_listing_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX interests_listing_idx ON public.interests USING btree (listing_id);


--
-- Name: listings_commodity_status_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX listings_commodity_status_idx ON public.listings USING btree (commodity_id, status);


--
-- Name: listings_farmer_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX listings_farmer_idx ON public.listings USING btree (farmer_id);


--
-- Name: markets_location_idx; Type: INDEX; Schema: public; Owner: agribridge_user
--

CREATE INDEX markets_location_idx ON public.markets USING gist (location);


--
-- Name: demands demands_buyer_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.demands
    ADD CONSTRAINT demands_buyer_id_fkey FOREIGN KEY (buyer_id) REFERENCES public.users(id);


--
-- Name: demands demands_commodity_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.demands
    ADD CONSTRAINT demands_commodity_id_fkey FOREIGN KEY (commodity_id) REFERENCES public.commodities(id);


--
-- Name: interests interests_demand_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.interests
    ADD CONSTRAINT interests_demand_id_fkey FOREIGN KEY (demand_id) REFERENCES public.demands(id);


--
-- Name: interests interests_listing_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.interests
    ADD CONSTRAINT interests_listing_id_fkey FOREIGN KEY (listing_id) REFERENCES public.listings(id);


--
-- Name: listings listings_commodity_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.listings
    ADD CONSTRAINT listings_commodity_id_fkey FOREIGN KEY (commodity_id) REFERENCES public.commodities(id);


--
-- Name: listings listings_farmer_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.listings
    ADD CONSTRAINT listings_farmer_id_fkey FOREIGN KEY (farmer_id) REFERENCES public.users(id);


--
-- Name: price_observations price_observations_commodity_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.price_observations
    ADD CONSTRAINT price_observations_commodity_id_fkey FOREIGN KEY (commodity_id) REFERENCES public.commodities(id);


--
-- Name: price_observations price_observations_ingest_run_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.price_observations
    ADD CONSTRAINT price_observations_ingest_run_id_fkey FOREIGN KEY (ingest_run_id) REFERENCES public.ingest_runs(id);


--
-- Name: price_observations price_observations_market_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.price_observations
    ADD CONSTRAINT price_observations_market_id_fkey FOREIGN KEY (market_id) REFERENCES public.markets(id);


--
-- Name: price_observations price_observations_variety_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.price_observations
    ADD CONSTRAINT price_observations_variety_id_fkey FOREIGN KEY (variety_id) REFERENCES public.varieties(id);


--
-- Name: quarantined_rows quarantined_rows_ingest_run_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.quarantined_rows
    ADD CONSTRAINT quarantined_rows_ingest_run_id_fkey FOREIGN KEY (ingest_run_id) REFERENCES public.ingest_runs(id);


--
-- Name: user_sessions user_sessions_user_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.user_sessions
    ADD CONSTRAINT user_sessions_user_id_fkey FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;


--
-- Name: varieties varieties_commodity_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: agribridge_user
--

ALTER TABLE ONLY public.varieties
    ADD CONSTRAINT varieties_commodity_id_fkey FOREIGN KEY (commodity_id) REFERENCES public.commodities(id);


--
-- PostgreSQL database dump complete
--

