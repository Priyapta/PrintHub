use std::{collections::HashSet, num::NonZeroU32, time::Duration};

use printer_core::{Endpoint, Error, JobIdentity, JobStatus, PrinterBackend, Timeout};
use printer_engine::IppBackend;

pub(super) struct JobCommand {
    job: JobIdentity,
    timeout: Timeout,
    cancel: bool,
}

pub(super) fn parse(args: &[&str]) -> Result<JobCommand, &'static str> {
    let (action, args) = args
        .split_first()
        .ok_or("Gunakan job status atau job cancel.")?;
    let cancel = match *action {
        "status" => false,
        "cancel" => true,
        _ => return Err("Gunakan job status atau job cancel."),
    };
    let mut endpoint = None;
    let mut id = None;
    let mut seconds = 5;
    let mut seen = HashSet::new();
    let (pairs, remainder) = args.as_chunks::<2>();
    for &[flag, value] in pairs {
        if !seen.insert(flag) {
            return Err("Opsi job tidak boleh diulang.");
        }
        match flag {
            "--uri" => {
                endpoint = Some(
                    Endpoint::parse(value)
                        .map_err(|_| "URI printer tidak valid atau belum didukung.")?,
                )
            }
            "--id" => {
                id = value
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n <= i32::MAX as u32)
                    .filter(|_| value.bytes().all(|b| b.is_ascii_digit()))
                    .and_then(NonZeroU32::new)
            }
            "--timeout" => {
                seconds = value
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (1..=60).contains(n))
                    .filter(|_| value.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or("Timeout harus berupa bilangan bulat 1–60 detik.")?
            }
            _ => return Err("Opsi job belum didukung. Gunakan printhub --help."),
        }
    }
    if !remainder.is_empty() {
        return Err("Opsi job membutuhkan nilai.");
    }
    Ok(JobCommand {
        job: JobIdentity {
            printer: endpoint.ok_or("Job membutuhkan --uri printer eksplisit.")?,
            id: id.ok_or("Job membutuhkan --id berupa bilangan bulat 1–2147483647.")?,
            uri: None,
        },
        timeout: Timeout::new(Duration::from_secs(seconds)).map_err(|_| "Timeout tidak valid.")?,
        cancel,
    })
}

impl JobCommand {
    pub(super) fn run(self) -> Result<(), Error> {
        if self.cancel {
            IppBackend.cancel_job(&self.job, self.timeout)?;
            println!(
                "Permintaan pembatalan diterima untuk job-id {}.",
                self.job.id
            );
            println!("Job belum tentu berhenti; periksa job status untuk memastikan canceled.");
        } else {
            let job = IppBackend.job_status(&self.job, self.timeout)?;
            println!("Printer: {}", job.identity.printer.as_str());
            println!("job-id: {}", job.identity.id);
            if let Some(uri) = job.identity.uri {
                println!("Job URI: {}", uri.as_str());
            }
            let status = match job.status {
                JobStatus::Pending => "pending".into(),
                JobStatus::Held => "pending-held".into(),
                JobStatus::Processing => "processing".into(),
                JobStatus::Stopped => "processing-stopped".into(),
                JobStatus::Completed => "completed".into(),
                JobStatus::Canceled => "canceled".into(),
                JobStatus::Aborted => "aborted".into(),
                JobStatus::Unknown(value) => format!(
                    "unknown ({})",
                    value.as_deref().unwrap_or("absent").escape_debug()
                ),
            };
            println!("Status job dari printer: {status}");
        }
        Ok(())
    }
}
