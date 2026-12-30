# Changelog

## 0.6.0 - 2026-12-30 13:08:39Z

### 🐛 Bug Fixes

- *(types)* [**breaking**] Allow functions as command argument values

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.5.9 - 2026-12-29 13:33:24Z

### 🚀 Features

- *(client)* Additional headers for every request

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.5.8 - 2026-12-28 14:02:51Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.5.7 - 2026-12-11 09:49:03Z

### 🚀 Features

- *(client)* Optional connect and request timeouts

## 0.5.6 - 2026-12-10 10:47:59Z

### 🐛 Bug Fixes

- *(event_stream)* Decode numeric state of acknowledgement events

## 0.5.5 - 2026-12-09 09:22:25Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.5.4 - 2026-12-07 15:43:15Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.5.3 - 2026-12-04 09:27:01Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.5.2 - 2026-11-25 15:10:12Z

### 🐛 Bug Fixes

- *(actions)* Do not send unset optional fields

## 0.5.1 - 2026-11-25 14:30:07Z

### 🐛 Bug Fixes

- *(downtime)* Remove downtimes by Downtime filter, child options names

## 0.5.0 - 2026-11-25 13:34:59Z

### 🐛 Bug Fixes

- *(checkable)* [**breaking**] Last_check_result is None for never checked
  objects

## 0.4.5 - 2026-11-25 12:27:57Z

### 🚀 Features

- *(config)* Shared instance config files and client certificate auth

## 0.4.4 - 2026-11-23 10:49:57Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.4.3 - 2026-11-19 12:17:08Z

### 🐛 Bug Fixes

- *(schedule-downtime)* Allow service downtimes

## 0.4.2 - 2026-11-16 15:16:34Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.4.1 - 2026-10-30 12:54:08Z

### 🐛 Bug Fixes

- Decode an empty service_name of downtimes, comments and notifications as None

## 0.4.0 - 2026-10-30 12:32:39Z

### 🐛 Bug Fixes

- [**breaking**] Make active, paused and ha_mode of IcingaConfigObject optional

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update tokio to 1.54.1 for RUSTSEC-2026-0384
- *(dependencies)* Update dependencies

## 0.3.2 - 2026-10-21 09:11:44Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.3.1 - 2026-08-26 14:23:22Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.3.0 - 2026-06-09 10:43:31Z

### ⚙️ Miscellaneous Tasks

- *(template)* Update repository to latest rust-templates standards
- *(template)* Sync release.sh and Cross.toml with lib template
- *(dependencies)* Update dependencies

## 0.2.23 - 2026-06-09 10:41:57Z

### ⚙️ Miscellaneous Tasks

- *(template)* Update repository to latest rust-templates standards
- *(template)* Sync release.sh and Cross.toml with lib template
- *(dependencies)* Update dependencies

## 0.2.22 - 2026-04-08 11:59:35Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.2.21 - 2026-03-12 15:47:39Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.2.20 - 2026-02-09 15:54:10Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.2.19 - 2026-01-06 09:10:17Z

### 🚀 Features

- *(release)* Add release.sh and cliff.toml

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.2.18

update dependencies

## 0.2.17

update dependencies
fix elided lifetime warnings

## 0.2.16

update dependencies

## 0.2.15

update dependencies

## 0.2.14

update dependencies

## 0.2.13

update dependencies

## 0.2.12

update dependencies

## 0.2.11

update dependencies

## 0.2.10

update dependencies

## 0.2.9

update dependencies

## 0.2.8

update dependencies

## 0.2.7

update dependencies

## 0.2.6

update dependencies

## 0.2.5

upgrade dependencies
update deny.toml to new format

## 0.2.4

upgrade dependencies

## 0.2.3

upgrade dependencies

## 0.2.2

upgrade dependencies

## 0.2.1

upgrade dependencies

## 0.2.0

update dependencies including some incompatible ones

## 0.1.17

fix SPDX license expression in Cargo.toml
replace dotenv (unmaintained) with dotenvy
update dependencies to get new versions of tracing-subscriber and
pretty-assertions without unmaintained dependencies

## 0.1.16

fix private fields in action response types that were not supposed to be private

## 0.1.15

allow all uppercase Compat deserialization names for notification type enum

## 0.1.14

fix deserialization of state field in StateChange event stream event

## 0.1.13

missed adding QueryableObject implementations in the macro generating
implementations without joins originally, this version fixes that

## 0.1.12

add derived Copy instances to enums

## 0.1.11

add method to CustomVarHolder trait to deserialize the serde\_json::Value
directly into a user supplied type

## 0.1.10

add trait CustomVarHolder to make retrieving custom vars easier since they
are often in a relatively deeply nested field

## 0.1.9

add optional Enumoid instances to enums (feature flag enumoid; default off)

## 0.1.8

add PartialEq and Eq instances to more types

## 0.1.7

add Queryable trait to allow writing of generic code for list queries without
any filtering (ListHosts for all hosts, ListServices for all services,...)

## 0.1.6

optionally split config loading and use to allow using config that was
previously loaded or config that wasn't stored in a TOML file at all

## 0.1.5

Add Hash, PartialEq, Eq, PartialOrd, Ord to enums and other types where
appropriate/possible

## 0.1.4

Make clients Clone to support cloning to use them in multiple async tasks

## 0.1.3

Add Hash, PartialEq, Eq, PartialOrd, Ord to *Name types

## 0.1.2

Add Clone instances

## 0.1.1

Adjust visibility of fields in Icinga2 and Icinga2Async

## 0.1.0

Initial Release
