use nocturne_physics::Piano;
#[test]
fn other_string_receives_vibration_without_direct_strike() {
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        let mut p = Piano::keyboard(rate).unwrap();
        p.note_on(22, 0.0); // damper only
        p.note_on(21, 0.56);
        let mut data = vec![[0.; 8]; rate as usize / 20];
        p.process(&mut data);
        assert!(data.iter().flatten().all(|x| x.is_finite()));
        assert!(data.iter().all(|s| s[4] == 0.));
        assert!(data.iter().any(|s| s[3] > 0.));
        assert!(data.iter().any(|s| s[2].abs() > 1e-10));
        p.damper(0.53);
        p.note_off(21);
        p.note_off(22);
        p.process(&mut data);
        assert!((data.last().unwrap()[7] - 0.53).abs() < 1e-9);
        assert!(data.iter().any(|s| s[0].abs() > 1e-9));
    }
}

#[test]
fn pedal_moves_without_striking_the_neighbour() {
    for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
        let mut p = Piano::keyboard(rate).unwrap();
        let mut buf = vec![[0.; 8]; rate as usize * 7 / 100];
        p.damper(1.);
        p.process(&mut buf);
        assert!(buf.iter().all(|s| s[..7].iter().all(|&x| x == 0.)));
        assert!(buf.windows(2).all(|s| s[0][7] <= s[1][7]));
        assert_eq!(buf.last().unwrap()[7], 1.);
        assert!(p.note_on(21, 0.56));
        // No Note On at all for 22, including silent damper lifts.
        p.process(&mut buf);
        assert!(buf.iter().flatten().all(|x| x.is_finite()));
        assert!(buf.iter().any(|s| s[3] > 0.));
        assert!(buf.iter().all(|s| s[4] == 0. && s[6] == 0.));
        let peak = buf.iter().map(|s| s[2].abs()).fold(0., f64::max);
        assert!(peak > 1e-10);
        println!("{rate} Hz: key 22 force 0, peak velocity {peak:.9e}");
        p.note_off(21);
        for value in [64., 0.] {
            p.damper(value / 127.);
            p.process(&mut buf);
            assert!(buf.windows(2).all(|s| s[0][7] >= s[1][7]));
            assert_eq!(buf.last().unwrap()[7], value / 127.);
        }
    }
}
