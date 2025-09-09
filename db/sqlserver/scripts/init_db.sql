CREATE DATABASE MyDatabase;
GO
USE MyDatabase;
CREATE TABLE MyTable (
    ID INT PRIMARY KEY,
    Data NVARCHAR(50)
);
GO
INSERT INTO MyTable (ID, Data) VALUES (1, 'Hello World');
GO
