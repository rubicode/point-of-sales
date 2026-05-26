use validator::Validate;
use crate::errors::AppError;

pub trait ValidateRequest: Sized {
    fn validate_request(self) -> Result<Self, AppError>;
}

impl<T> ValidateRequest for T
where
    T: Validate,
{
    fn validate_request(self) -> Result<Self, AppError> {
        self.validate()
            .map_err(|e| {
                let mut field_errors = Vec::new();
                for (field, errs) in e.field_errors() {
                    let msgs: Vec<String> = errs
                        .iter()
                        .map(|err| {
                            err.message
                                .clone()
                                .unwrap_or_else(|| std::borrow::Cow::Borrowed("invalid format"))
                                .into_owned()
                        })
                        .collect();
                    field_errors.push(format!("{} ({})", field, msgs.join(", ")));
                }
                AppError::Validation(field_errors.join(", "))
            })?;
        Ok(self)
    }
}
