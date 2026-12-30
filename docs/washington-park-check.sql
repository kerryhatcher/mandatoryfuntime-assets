-- Local inventory only. Counts include features touching the boundary.
BEGIN READ ONLY;
SET LOCAL statement_timeout = '15s';
WITH park AS (
  SELECT parcel_no, geom FROM county.parcels WHERE parcel_no = 'Q0730648'
)
SELECT parcel_no, ST_SRID(geom) AS srid, ST_IsValid(geom) AS valid,
  (SELECT count(*) FROM property.assessor_buildings b WHERE ST_Intersects(b.geom, p.geom)) AS assessor,
  (SELECT count(*) FROM osm.buildings b WHERE ST_Intersects(b.geom, p.geom)) AS osm,
  (SELECT count(*) FROM overture.buildings b WHERE ST_Intersects(b.geom, p.geom)) AS overture
FROM park p;
ROLLBACK;
