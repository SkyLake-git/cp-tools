use crate::atcoder::session::get_atcoder_submission_url;
use crate::constants::format_progress;
use crate::def::submission::Submission;
use crate::def::testcase::{TestcaseResult, Token};
use crate::modern_log::format_link;
use crate::tester::judge::TestResult;
use chrono::{Local, TimeZone};
use dialoguer::console::{Alignment, pad_str, truncate_str};
use owo_colors::OwoColorize;
use unicode_width::UnicodeWidthStr;

pub fn make_ascii_escape_move(row: i32) -> String {
    let suf = if row > 0 { "F" } else { "E" };
    format!("\x1b[{}{}", row.abs(), suf)
}
pub fn print_testcase_result(res: TestcaseResult) {
    println!(
        "┏━ {}",
        format!(
            "{}: {} {}",
            format!("{}", res.testcase.label).bright_white(),
            res.result,
            format!(" {:>4}ms / {} ms", res.execution_time, res.time_limit).cyan()
        )
    );

    let mut expected_str: String;
    let mut actual_str: String;

    if res.units.is_some() {
        expected_str = "".to_owned();
        actual_str = "".to_owned();
        for unit_res in res.units.unwrap() {
            let ex = format!("{}", unit_res.unit.expected);
            let ac = format!(
                "{}",
                Token {
                    text: unit_res.unit.actual.text,
                    separator_after: unit_res.unit.expected.separator_after
                }
            );
            if unit_res.judge {
                expected_str.push_str(ex.bright_green().to_string().as_str());
                actual_str.push_str(ac.bright_green().to_string().as_str());
            } else {
                expected_str.push_str(ex.bright_red().to_string().as_str());
                actual_str.push_str(ac.bright_red().to_string().as_str());
            }
        }
        expected_str += "\n";
        actual_str += "\n";
    } else {
        expected_str = res.testcase.output.to_owned() + "\n";
        actual_str = res.actual.trim_end().to_owned() + "\n";
    }

    println!("{}", "IN:".bright_cyan().underline());
    println!("{}", res.testcase.input);
    println!("{}", "EXPECTED:".bright_magenta().underline());
    print!("{}", expected_str);
    println!("{}", "ACTUAL:".bright_magenta().underline());
    print!("{}", actual_str);

    if !res.stderr.is_empty() {
        println!("{}", "ERR:".bright_red().underline());
        print!("{}", res.stderr);
    }
    println!();
}

pub fn print_submissions(submissions: &Vec<Submission>, limit: usize) {
    let mut max_sizes = vec![0; 5];
    let mut contents = Vec::new();
    let mut urls = Vec::new();
    let alignments = vec![
        Alignment::Left,
        Alignment::Left,
        Alignment::Right,
        Alignment::Right,
        Alignment::Left,
    ];

    for submission in submissions {
        let created = Local
            .timestamp_opt(submission.created, 0)
            .unwrap()
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();

        let mut res = pad_str(
            submission.result.clone().to_string().as_str(),
            5,
            Alignment::Right,
            None,
        )
        .into_owned()
            + " ";
        if submission.progress_current.is_some() && submission.progress_max.is_some() {
            res += format!(
                "{}/{} {}",
                submission.progress_current.unwrap(),
                submission.progress_max.unwrap(),
                format_progress(
                    submission.progress_current.unwrap(),
                    submission.progress_max.unwrap(),
                    10
                )
            )
            .as_str();
        }

        let content = vec![
            created,
            truncate_str(submission.problem.clone().as_str(), 27, "...").to_string(),
            if submission.progress_current.is_none()
                && submission.result != TestResult::WaitingForJudge
            {
                submission.execution_time.clone().to_string() + " ms"
            } else {
                "".to_owned()
            },
            if submission.progress_current.is_none()
                && submission.result != TestResult::WaitingForJudge
            {
                submission.memory_usage.clone().to_string() + " KiB"
            } else {
                "".to_owned()
            },
            res,
        ];

        for (i, value) in content.iter().enumerate() {
            let visible = dialoguer::console::strip_ansi_codes(value).into_owned();
            let width = UnicodeWidthStr::width(visible.as_str());
            max_sizes[i] = max_sizes[i].max(width);
        }

        contents.push(content);
        urls.push(
            get_atcoder_submission_url(&submission.task_id, submission.submission_id)
                .expect("failed get submission url"),
        );

        if contents.len() >= limit {
            break;
        }
    }

    for (content, url) in contents.iter().zip(urls) {
        let padded: Vec<String> = content
            .iter()
            .zip(&max_sizes)
            .zip(&alignments)
            .map(|((value, &width), &align)| pad_str(value, width, align, None).into_owned())
            .collect();

        let s = "┃ ".to_owned() + padded.join(" ┃ ").as_str() + " ┃";
        println!("{}", format_link(&s, url.as_str()));
    }
}
