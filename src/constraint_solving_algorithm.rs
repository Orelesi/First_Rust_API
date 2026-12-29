use chrono::{DateTime, Utc};

use crate::models::BookingInterval;

pub fn bookings_overlap(start_a: DateTime<Utc>, end_a: DateTime<Utc>, start_b: DateTime<Utc>, end_b: DateTime<Utc>) -> bool {
    let overlap = start_a < end_b && start_b < end_a;
    overlap
}

pub fn is_valid_interval(start_time: DateTime<Utc>, end_time: DateTime<Utc>) -> bool {
    if start_time < end_time{
        return true;
    } else {
        return false;
    }
}

pub fn booking_fits_availability(booking_start: DateTime<Utc>, booking_end: DateTime<Utc>, available_from: DateTime<Utc>, available_until: DateTime<Utc>) -> bool {
    let fit_availability = booking_start >= available_from && booking_end <= available_until;
    fit_availability
}

pub fn is_walker_available(booking_start: DateTime<Utc>, booking_end: DateTime<Utc>, available_from: DateTime<Utc>, available_until: DateTime<Utc>, existing_bookings: &[BookingInterval]) -> bool {
    let has_conflict = existing_bookings.iter().any(|booking| {
        bookings_overlap(booking_start, booking_end, booking.start, booking.end)
    });
    let worker_available = is_valid_interval(booking_start, booking_end) && booking_fits_availability(booking_start, booking_end, available_from, available_until) && !has_conflict;
    worker_available
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn test_overlapping_bookings() {
        let start_a = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let end_a = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();

        let start_b = Utc.with_ymd_and_hms(2026, 12, 27, 10, 30, 0).unwrap();
        let end_b = Utc.with_ymd_and_hms(2026, 12, 27, 11, 30, 0).unwrap();

        assert!(bookings_overlap(start_a, end_a, start_b, end_b));
    }

    #[test]
    fn test_adjacent_bookings() {
        let start_a = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let end_a = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();

        let start_b = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();
        let end_b = Utc.with_ymd_and_hms(2026, 12, 27, 12, 0, 0).unwrap();

        assert!(!bookings_overlap(start_a, end_a, start_b, end_b));
    }

    #[test]
    fn test_separate_bookings() {
        let start_a = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let end_a = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();

        let start_b = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();
        let end_b = Utc.with_ymd_and_hms(2026, 12, 27, 12, 0, 0).unwrap();

        assert!(!bookings_overlap(start_a, end_a, start_b, end_b));
    }

    #[test]
    fn test_booking_inside_another() {
        let start_a = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let end_a = Utc.with_ymd_and_hms(2026, 12, 27, 12, 0, 0).unwrap();

        let start_b = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let end_b = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();

        assert!(bookings_overlap(start_a, end_a, start_b, end_b));
    }

    #[test]
    fn test_booking_contains_another() {
        let start_a = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let end_a = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();

        let start_b = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let end_b = Utc.with_ymd_and_hms(2026, 12, 27, 12, 0, 0).unwrap();

        assert!(bookings_overlap(start_a, end_a, start_b, end_b));
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn test_valid_interval() {
        let start = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();

        assert!(is_valid_interval(start, end));
    }

    #[test]
    fn test_invalid_interval_end_before_start() {
        let start = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();

        assert!(!is_valid_interval(start, end));
    }

    #[test]
    fn test_invalid_interval_equal_times() {
        let start = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();

        assert!(!is_valid_interval(start, end));
    }


    #[test]
    fn test_booking_inside_availability() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 27, 11, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 27, 17, 0, 0).unwrap();
    
        assert!(booking_fits_availability(
            booking_start, booking_end, available_from, available_until
        ));
    }
    
    #[test]
    fn test_booking_starts_before_availability() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 27, 8, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 27, 10, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 27, 17, 0, 0).unwrap();
    
        assert!(!booking_fits_availability(
            booking_start, booking_end, available_from, available_until
        ));
    }
    
    #[test]
    fn test_booking_ends_after_availability() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 27, 16, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 27, 18, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 27, 17, 0, 0).unwrap();
    
        assert!(!booking_fits_availability(
            booking_start, booking_end, available_from, available_until
        ));
    }
    
    #[test]
    fn test_booking_exactly_matches_availability() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 27, 17, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 27, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 27, 17, 0, 0).unwrap();
    
        assert!(booking_fits_availability(
            booking_start, booking_end, available_from, available_until
        ));
    }

    #[test]
    fn test_walker_available_with_no_existing_bookings() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 28, 10, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 28, 11, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 28, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 28, 17, 0, 0).unwrap();
    
        let existing_bookings: Vec<BookingInterval> = vec![];
    
        assert!(is_walker_available(
            booking_start, booking_end,
            available_from, available_until,
            &existing_bookings
        ));
    }
    
    #[test]
    fn test_walker_available_with_no_conflicting_bookings() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 28, 10, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 28, 11, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 28, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 28, 17, 0, 0).unwrap();
    
        let existing_bookings = vec![
            BookingInterval {
                start: Utc.with_ymd_and_hms(2026, 12, 28, 12, 0, 0).unwrap(),
                end: Utc.with_ymd_and_hms(2026, 12, 28, 13, 0, 0).unwrap(),
            },
            BookingInterval {
                start: Utc.with_ymd_and_hms(2026, 12, 28, 14, 0, 0).unwrap(),
                end: Utc.with_ymd_and_hms(2026, 12, 28, 15, 0, 0).unwrap(),
            },
        ];
    
        assert!(is_walker_available(
            booking_start, booking_end,
            available_from, available_until,
            &existing_bookings
        ));
    }
    
    #[test]
    fn test_walker_unavailable_with_one_conflicting_booking() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 28, 10, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 28, 11, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 28, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 28, 17, 0, 0).unwrap();
    
        let existing_bookings = vec![
            BookingInterval {
                start: Utc.with_ymd_and_hms(2026, 12, 28, 10, 30, 0).unwrap(),
                end: Utc.with_ymd_and_hms(2026, 12, 28, 11, 30, 0).unwrap(),
            },
        ];
    
        assert!(!is_walker_available(
            booking_start, booking_end,
            available_from, available_until,
            &existing_bookings
        ));
    }
    
    #[test]
    fn test_walker_unavailable_when_one_of_multiple_bookings_conflicts() {
        let booking_start = Utc.with_ymd_and_hms(2026, 12, 28, 10, 0, 0).unwrap();
        let booking_end = Utc.with_ymd_and_hms(2026, 12, 28, 11, 0, 0).unwrap();
    
        let available_from = Utc.with_ymd_and_hms(2026, 12, 28, 9, 0, 0).unwrap();
        let available_until = Utc.with_ymd_and_hms(2026, 12, 28, 17, 0, 0).unwrap();
    
        let existing_bookings = vec![
            BookingInterval {
                start: Utc.with_ymd_and_hms(2026, 12, 28, 12, 0, 0).unwrap(),
                end: Utc.with_ymd_and_hms(2026, 12, 28, 13, 0, 0).unwrap(),
            },
            BookingInterval {
                start: Utc.with_ymd_and_hms(2026, 12, 28, 10, 30, 0).unwrap(),
                end: Utc.with_ymd_and_hms(2026, 12, 28, 11, 30, 0).unwrap(),
            },
        ];
    
        assert!(!is_walker_available(
            booking_start, booking_end,
            available_from, available_until,
            &existing_bookings
        ));
    }
}