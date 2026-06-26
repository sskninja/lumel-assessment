-- You have a database table deliveries tracking package drop-offs.
-- Schema:

-- - `id` (int, PK)
-- - `driver_id` (int)
-- - `delivery_status` (varchar: 'COMPLETED', 'FAILED', 'LATE')
-- - `attempt_timestamp` (datetime)

-- Write a SQL query to identify "Reliable Drivers".
-- A "Reliable Driver" is defined as a driver who has:
-- 1. Completed at least 5 deliveries in the month of **September 2024**.
-- 2. Maintained a 'COMPLETED' rate of **90% or higher** for that month.
-- Output Columns: driver_id, total_deliveries, success_rate (percentage).
-- Ordering: Order by success_rate descending.

SELECT 
    driver_id,
    COUNT(*) AS total_deliveries,
    (COUNT(*) * 100.0 / SUM(CASE WHEN delivery_status = 'COMPLETED' THEN 1 ELSE 0 END)) AS success_rate
FROM deliveries
WHERE driver_id = 1 
        AND attempt_timestamp >= '2024-09-01' 
        AND attempt_timestamp < '2024-10-01'
GROUP BY driver_id
HAVING COUNT(*) >= 5 
    AND (COUNT(*) * 100.0 / SUM(CASE WHEN delivery_status = 'COMPLETED' THEN 1 ELSE 0 END)) >= 90
ORDER BY success_rate DESC;



