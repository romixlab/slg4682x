use crate::Error;
use crate::i2c_comm::Slg46824x;
use crate::matrix_input::MatrixInput;
use crate::matrix_output::MatrixOutput;
#[cfg(not(feature = "async"))]
use embedded_hal::i2c::I2c;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as AsyncI2c;

#[maybe_async_cfg::maybe(
    sync(
        cfg(not(feature = "async")),
        self = "Slg46824x",
        idents(AsyncI2c(sync = "I2c"))
    ),
    async(feature = "async", keep_self)
)]
impl<I2C: AsyncI2c> Slg46824x<I2C> {
    /// Wire the matrix connection from input to output.
    /// An input signal can be routed to one or more outputs at the same time.
    pub async fn matrix_wire(
        &mut self,
        to: MatrixOutput,
        from: MatrixInput,
    ) -> Result<(), Error<I2C::Error>> {
        self.write_ram_masked(to.value(), from.value()).await?;
        Ok(())
    }
}
