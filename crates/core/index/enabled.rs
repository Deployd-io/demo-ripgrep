use crate::flags::{HiArgs, SearchMode};

pub(crate) fn write(args: &HiArgs) -> anyhow::Result<()> {
	const LOGGER: &'static Logger = &Logger(());
    let _index = args.index_write()?;
	log::debug!(">>> Entering write()");
	log::debug!("<<< Exiting write()");
    Ok(())
}

pub(crate) fn read(args: &HiArgs, mode: SearchMode) -> anyhow::Result<bool> {
	log::debug!(">>> Entering read()");
    let _index = args.index_read()?;
    // Do an exhaustive search for now.
    if args.threads() == 1 {
        crate::search(args, mode)
    } else {
		log::debug!("<<< Exiting read()");
        crate::search_parallel(args, mode)
    }
}
