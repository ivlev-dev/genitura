use super::*;
use genitura_core::{InputError, JulianDate};

fn tdb(jd: f64) -> JulianDate<Tdb> {
    JulianDate::<Tdb>::from_jd(jd).expect("finite TDB JD")
}

fn assert_send_sync<T: Send + Sync>() {}
fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
fn assert_object_safe(_: &dyn Ephemeris) {}

struct TestEphemeris {
    info: EphemerisInfo,
    bodies: Vec<BodyInfo>,
}

impl TestEphemeris {
    fn new() -> Self {
        let validity = ValidityWindow::new(tdb(0.0), tdb(3_000_000.0)).expect("valid window");
        let sun_info = BodyInfo::new(Body::Sun, "SYNTHETIC", validity, Accuracy::unspecified())
            .expect("valid body info");
        let moon_info = BodyInfo::new(Body::Moon, "SYNTHETIC", validity, Accuracy::unspecified())
            .expect("valid body info");
        Self {
            info: EphemerisInfo::new("test", "synthetic", None, "BarycentricEclipticJ2000", "TDB")
                .expect("valid engine info"),
            bodies: vec![sun_info, moon_info],
        }
    }

    fn encoded_state(&self, body: Body, time: JulianDate<Tdb>) -> BarycentricState {
        let body_code = match body {
            Body::Sun => 1.0,
            Body::Moon => 2.0,
            _ => 3.0,
        };
        BarycentricState::new([time.to_jd(), body_code, 0.0], [1.0, 0.0, 0.0])
            .expect("finite synthetic state")
    }
}

impl Ephemeris for TestEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.bodies.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        BarycentricState::new([time.to_jd(), 10.0, 0.0], [0.5, 0.0, 0.0]).map_err(|_| {
            EphemerisError::InvalidOutput {
                body: Body::Moon,
                engine: self.info.engine().to_owned(),
            }
        })
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let Some(info) = self.body_info(body) else {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        };
        let validity = info.validity();
        if !validity.contains(time) {
            return Err(EphemerisError::OutOfValidity {
                body,
                requested_tdb: time,
                valid_start_tdb: validity.start_tdb(),
                valid_end_tdb: validity.end_tdb(),
            });
        }
        Ok(self.encoded_state(body, time))
    }

    fn states_into(
        &self,
        body: Body,
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        if out.len() != times.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: times.len(),
                found: out.len(),
            });
        }
        if self.body_info(body).is_none() {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        }
        for (slot, time) in out.iter_mut().zip(times) {
            *slot = self.state(body, *time)?;
        }
        Ok(())
    }

    fn states_for_bodies_into(
        &self,
        bodies: &[Body],
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        let expected =
            times
                .len()
                .checked_mul(bodies.len())
                .ok_or(EphemerisError::LengthMismatch {
                    expected: usize::MAX,
                    found: out.len(),
                })?;
        if out.len() != expected {
            return Err(EphemerisError::LengthMismatch {
                expected,
                found: out.len(),
            });
        }
        if times.is_empty() || bodies.is_empty() {
            return Ok(());
        }
        for body in bodies {
            if self.body_info(*body).is_none() {
                return Err(EphemerisError::UnsupportedBody {
                    body: *body,
                    engine: self.info.engine().to_owned(),
                });
            }
        }
        for (time_index, time) in times.iter().enumerate() {
            for (body_index, body) in bodies.iter().enumerate() {
                out[time_index * bodies.len() + body_index] = self.state(*body, *time)?;
            }
        }
        Ok(())
    }
}

#[test]
fn contract_types_are_object_safe_and_thread_safe() {
    let engine = TestEphemeris::new();
    let dynamic: &dyn Ephemeris = &engine;
    assert_object_safe(dynamic);

    assert_send_sync::<BarycentricState>();
    assert_send_sync::<ValidityWindow>();
    assert_send_sync::<BodyInfo>();
    assert_send_sync::<Accuracy>();
    assert_send_sync::<EphemerisInfo>();
    assert_send_sync::<TestEphemeris>();
    assert_send_sync::<&dyn Ephemeris>();
    assert_send_sync::<Box<dyn Ephemeris>>();

    assert_error::<EphemerisError>();
    assert_error::<Error>();
}

#[test]
fn barycentric_state_validates_components_and_clears_negative_zero() {
    let state = BarycentricState::new([1.0, -0.0, 3.0], [0.1, -0.2, -0.0]).expect("finite state");
    assert_eq!(state.position_au(), [1.0, 0.0, 3.0]);
    assert!(state.position_au()[1].is_sign_positive());
    assert_eq!(state.velocity_au_per_day(), [0.1, -0.2, 0.0]);
    assert!(state.velocity_au_per_day()[2].is_sign_positive());

    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            BarycentricState::new([invalid, 0.0, 0.0], [0.0; 3]),
            Err(Error::Input(InputError::NonFinite {
                field: "barycentric_state.position_au"
            }))
        ));
        assert!(matches!(
            BarycentricState::new([0.0; 3], [0.0, invalid, 0.0]),
            Err(Error::Input(InputError::NonFinite {
                field: "barycentric_state.velocity_au_per_day"
            }))
        ));
    }
}

#[test]
fn validity_window_is_inclusive_and_validated() {
    let start = tdb(100.0);
    let end = tdb(200.0);
    let window = ValidityWindow::new(start, end).expect("valid window");
    assert_eq!(window.start_tdb(), start);
    assert_eq!(window.end_tdb(), end);
    assert!(window.contains(start));
    assert!(window.contains(end));
    assert!(window.contains(tdb(150.0)));
    assert!(!window.contains(tdb(99.999)));
    assert!(!window.contains(tdb(200.001)));
    assert!(ValidityWindow::new(start, start).is_ok());

    assert!(matches!(
        ValidityWindow::new(end, start),
        Err(Error::Input(InputError::InvalidValue {
            field: "validity_window",
            ..
        }))
    ));
}

#[test]
fn accuracy_validates_and_reports_values() {
    assert_eq!(Accuracy::default(), Accuracy::unspecified());
    assert!(Accuracy::unspecified().is_unspecified());
    assert_eq!(Accuracy::unspecified().longitude_arcsec(), None);
    assert_eq!(Accuracy::unspecified().latitude_arcsec(), None);
    assert_eq!(Accuracy::unspecified().calibrated_arcsec(), None);

    let calibrated = Accuracy::calibrated(-0.0, 1.5).expect("valid accuracy");
    assert!(!calibrated.is_unspecified());
    assert_eq!(calibrated.longitude_arcsec(), Some(0.0));
    assert!(
        calibrated
            .longitude_arcsec()
            .expect("some")
            .is_sign_positive()
    );
    assert_eq!(calibrated.latitude_arcsec(), Some(1.5));
    assert_eq!(calibrated.calibrated_arcsec(), Some((0.0, 1.5)));

    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Accuracy::calibrated(invalid, 1.0),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
        assert!(matches!(
            Accuracy::calibrated(1.0, invalid),
            Err(Error::Input(InputError::NonFinite { .. }))
        ));
    }
    assert!(matches!(
        Accuracy::calibrated(-0.1, 1.0),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
    assert!(matches!(
        Accuracy::calibrated(1.0, -0.1),
        Err(Error::Input(InputError::OutOfRange { .. }))
    ));
}

#[test]
fn body_info_rejects_empty_source() {
    let validity = ValidityWindow::new(tdb(100.0), tdb(200.0)).expect("valid window");
    assert!(matches!(
        BodyInfo::new(Body::Sun, "", validity, Accuracy::unspecified()),
        Err(Error::Input(InputError::InvalidValue {
            field: "body_info.source",
            ..
        }))
    ));
    let info =
        BodyInfo::new(Body::Sun, "VSOP87E", validity, Accuracy::unspecified()).expect("valid");
    assert_eq!(info.body(), Body::Sun);
    assert_eq!(info.source(), "VSOP87E");
    assert_eq!(info.validity(), validity);
    assert_eq!(info.accuracy(), Accuracy::unspecified());
}

#[test]
fn trait_object_dispatch_and_date_major_batches() {
    let engine = TestEphemeris::new();
    let dynamic: &dyn Ephemeris = &engine;

    assert_eq!(dynamic.info().engine(), "test");
    assert!(dynamic.supports(Body::Sun));
    assert!(!dynamic.supports(Body::Pluto));
    assert!(dynamic.body_info(Body::Sun).is_some());
    assert!(dynamic.body_info(Body::Pluto).is_none());
    let validity = dynamic.validity(Body::Sun).expect("validity for Sun");
    assert_eq!(validity.start_tdb(), tdb(0.0));

    let state = dynamic.state(Body::Sun, tdb(150.0)).expect("Sun state");
    assert_eq!(state.position_au()[0], 150.0);
    assert_eq!(state.position_au()[1], 1.0);

    let earth = dynamic.earth_state(tdb(150.0)).expect("Earth state");
    assert_eq!(earth.position_au()[0], 150.0);
    assert_eq!(earth.position_au()[1], 10.0);
    assert_eq!(earth.velocity_au_per_day()[0], 0.5);
    let moon_geo = dynamic
        .moon_geocentric_state(tdb(150.0))
        .expect("default Moon geocentric state");
    assert_eq!(moon_geo.position_au(), [0.0, -8.0, 0.0]);
    assert_eq!(moon_geo.velocity_au_per_day(), [0.5, 0.0, 0.0]);

    let times = [tdb(10.0), tdb(20.0), tdb(30.0)];
    let mut batch = [state; 3];
    dynamic
        .states_into(Body::Moon, &times, &mut batch)
        .expect("Moon batch");
    for (slot, time) in batch.iter().zip(times) {
        assert_eq!(*slot, engine.encoded_state(Body::Moon, time));
    }

    let bodies = [Body::Sun, Body::Moon];
    let mut matrix = [state; 6];
    dynamic
        .states_for_bodies_into(&bodies, &times, &mut matrix)
        .expect("date-major matrix");
    assert_eq!(matrix[0].position_au()[0], 10.0);
    assert_eq!(matrix[0].position_au()[1], 1.0);
    assert_eq!(matrix[1].position_au()[0], 10.0);
    assert_eq!(matrix[1].position_au()[1], 2.0);
    assert_eq!(matrix[2].position_au()[0], 20.0);
    assert_eq!(matrix[2].position_au()[1], 1.0);
    assert_eq!(matrix[3].position_au()[0], 20.0);
    assert_eq!(matrix[3].position_au()[1], 2.0);
}

#[test]
fn batch_length_validation_leaves_output_untouched_and_handles_empty() {
    let engine = TestEphemeris::new();
    let times = [tdb(10.0), tdb(20.0)];
    let sentinel = engine.encoded_state(Body::Mars, tdb(123.0));

    let mut out = [sentinel; 1];
    assert!(matches!(
        engine.states_into(Body::Sun, &times, &mut out),
        Err(EphemerisError::LengthMismatch {
            expected: 2,
            found: 1
        })
    ));
    assert_eq!(out, [sentinel]);

    let bodies = [Body::Sun, Body::Moon];
    let mut matrix = [sentinel; 3];
    assert!(matches!(
        engine.states_for_bodies_into(&bodies, &times, &mut matrix),
        Err(EphemerisError::LengthMismatch {
            expected: 4,
            found: 3
        })
    ));
    assert_eq!(matrix, [sentinel; 3]);

    let mut empty: [BarycentricState; 0] = [];
    engine
        .states_into(Body::Sun, &[], &mut empty)
        .expect("empty single-body batch");
    engine
        .states_for_bodies_into(&bodies, &[], &mut empty)
        .expect("empty time batch");
    engine
        .states_for_bodies_into(&[], &times, &mut empty)
        .expect("empty body batch");
}

#[test]
fn errors_are_typed_and_messages_do_not_echo_unbounded_backend_text() {
    let engine = TestEphemeris::new();
    let error = engine
        .state(Body::Pluto, tdb(150.0))
        .expect_err("Pluto is unsupported");
    assert_eq!(
        error,
        EphemerisError::UnsupportedBody {
            body: Body::Pluto,
            engine: "test".to_owned(),
        }
    );

    let error = engine
        .state(Body::Sun, tdb(4_000_000.0))
        .expect_err("date is outside validity");
    assert!(matches!(error, EphemerisError::OutOfValidity { .. }));
    assert!(error.to_string().contains("validity"));

    let long_message = "x".repeat(1_000);
    let backend = EphemerisError::Backend {
        engine: "test".to_owned(),
        message: long_message,
    };
    let rendered = backend.to_string();
    assert!(rendered.chars().count() < 250);
}
