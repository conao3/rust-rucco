use super::rucco_err::*;
use super::RuccoAtom;

use std::cell::RefCell;
use std::rc::Rc;
use std::rc::Weak;

pub type RuccoExpRef = Weak<RefCell<RuccoExp>>;
pub type RuccoExpRefStrong = Rc<RefCell<RuccoExp>>;

#[derive(Debug)]
pub enum RuccoExp {
    Atom(RuccoAtom),
    Cons { car: RuccoExpRef, cdr: RuccoExpRef },
}

impl std::fmt::Display for RuccoExp {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            RuccoExp::Atom(e) => write!(f, "{}", e),
            RuccoExp::Cons { .. } => {
                f.write_str("(")?;
                for (i, (car, cdr)) in self.cons_iter().map_err(|_| std::fmt::Error)?.enumerate() {
                    if i > 0 {
                        f.write_str(" ")?;
                    }
                    if let Some(car) = car.upgrade() {
                        write!(f, "{}", car.borrow())?;
                    } else {
                        f.write_str("#<invalid-reference>")?;
                    }
                    if let Some(cdr) = cdr.upgrade() {
                        match &*cdr.borrow() {
                            RuccoExp::Atom(RuccoAtom::Symbol(s)) if s == "nil" => {}
                            RuccoExp::Atom(atom) => write!(f, " . {atom}")?,
                            RuccoExp::Cons { .. } => {}
                        }
                    } else {
                        f.write_str(" . #<invalid-reference>")?;
                    }
                }
                f.write_str(")")
            }
        }
    }
}

impl PartialEq for RuccoExp {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (RuccoExp::Atom(e1), RuccoExp::Atom(e2)) => e1 == e2,
            (
                RuccoExp::Cons {
                    car: car1,
                    cdr: cdr1,
                },
                RuccoExp::Cons {
                    car: car2,
                    cdr: cdr2,
                },
            ) => {
                let (Some(car1), Some(car2), Some(cdr1), Some(cdr2)) = (
                    car1.upgrade(),
                    car2.upgrade(),
                    cdr1.upgrade(),
                    cdr2.upgrade(),
                ) else {
                    return false;
                };
                let (car1, car2, cdr1, cdr2) =
                    (car1.borrow(), car2.borrow(), cdr1.borrow(), cdr2.borrow());
                *car1 == *car2 && *cdr1 == *cdr2
            }
            _ => false,
        }
    }
}

impl<T> From<T> for RuccoExp
where
    T: Into<RuccoAtom>,
{
    fn from(t: T) -> Self {
        RuccoExp::Atom(t.into())
    }
}

impl std::convert::From<(&RuccoExpRef, &RuccoExpRef)> for RuccoExp {
    fn from((car, cdr): (&RuccoExpRef, &RuccoExpRef)) -> Self {
        RuccoExp::Cons {
            car: car.clone(),
            cdr: cdr.clone(),
        }
    }
}

impl std::convert::From<(RuccoExpRef, RuccoExpRef)> for RuccoExp {
    fn from((car, cdr): (RuccoExpRef, RuccoExpRef)) -> Self {
        RuccoExp::Cons { car, cdr }
    }
}

/// Constructors
impl RuccoExp {
    /// Create a RuccoExp::Atom::Symbol
    ///
    /// # Examples
    ///
    /// ```
    /// use rucco::types::*;
    ///
    /// let e = RuccoExp::new_symbol("a");
    ///
    /// assert_eq!(e, RuccoExp::Atom(RuccoAtom::Symbol("a".to_string())));
    /// ```
    pub fn new_symbol<T>(e: T) -> Self
    where
        T: Into<String>,
    {
        RuccoExp::Atom(RuccoAtom::new_symbol(e))
    }
}

/// Accessors
impl RuccoExp {
    pub fn car(&self) -> anyhow::Result<RuccoExpRefStrong> {
        match self {
            RuccoExp::Atom(_) => Err(anyhow::anyhow!(RuccoRuntimeErr::WrongTypeArgument {
                name: "car".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            })),
            RuccoExp::Cons { car, .. } => {
                Ok(car.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?)
            }
        }
    }

    pub fn car_weak(&self) -> anyhow::Result<RuccoExpRef> {
        match self {
            RuccoExp::Atom(_) => Err(anyhow::anyhow!(RuccoRuntimeErr::WrongTypeArgument {
                name: "car".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            })),
            RuccoExp::Cons { car, .. } => Ok(car.clone()),
        }
    }

    pub fn car_weak_ref(&self) -> anyhow::Result<&RuccoExpRef> {
        match self {
            RuccoExp::Atom(_) => Err(anyhow::anyhow!(RuccoRuntimeErr::WrongTypeArgument {
                name: "car".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            })),
            RuccoExp::Cons { car, .. } => Ok(car),
        }
    }

    pub fn cdr(&self) -> anyhow::Result<RuccoExpRefStrong> {
        match self {
            RuccoExp::Atom(_) => Err(anyhow::anyhow!(RuccoRuntimeErr::WrongTypeArgument {
                name: "cdr".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            })),
            RuccoExp::Cons { cdr, .. } => {
                Ok(cdr.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?)
            }
        }
    }

    pub fn cdr_weak(&self) -> anyhow::Result<RuccoExpRef> {
        match self {
            RuccoExp::Atom(_) => Err(anyhow::anyhow!(RuccoRuntimeErr::WrongTypeArgument {
                name: "cdr".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            })),
            RuccoExp::Cons { cdr, .. } => Ok(cdr.clone()),
        }
    }

    pub fn cdr_weak_ref(&self) -> anyhow::Result<&RuccoExpRef> {
        match self {
            RuccoExp::Atom(_) => Err(anyhow::anyhow!(RuccoRuntimeErr::WrongTypeArgument {
                name: "cdr".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            })),
            RuccoExp::Cons { cdr, .. } => Ok(cdr),
        }
    }

    pub fn extract_args<const N: usize, const M: usize>(
        &self,
        name: &str,
        nil_exp: &RuccoExpRef,
    ) -> anyhow::Result<[RuccoExpRefStrong; M]> {
        let args = self.iter_ptr()?.collect::<anyhow::Result<Vec<_>>>()?;

        if !(N <= args.len() && args.len() <= M) {
            anyhow::bail!(RuccoRuntimeErr::WrongNumberOfArguments {
                name: name.to_string(),
                expected: (N, M),
                actual: args.len()
            });
        }

        let nil_ptr = nil_exp.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?;

        let mut args = args.into_iter();
        Ok(std::array::from_fn(|_| {
            args.next().unwrap_or_else(|| nil_ptr.clone())
        }))
    }
}

// Iter

pub struct ConsIter {
    car: Option<RuccoExpRef>,
    cdr: Option<RuccoExpRef>,
}

impl Iterator for ConsIter {
    type Item = (RuccoExpRef, RuccoExpRef);

    fn next(&mut self) -> Option<Self::Item> {
        let car = self.car.take()?;
        let cdr = self.cdr.take()?;

        if let Some(cdr_ptr) = cdr.upgrade() {
            if let RuccoExp::Cons { car, cdr } = &*cdr_ptr.borrow() {
                self.car = Some(car.clone());
                self.cdr = Some(cdr.clone());
            }
        }
        Some((car, cdr))
    }
}

pub struct Iter(ConsIter);

impl Iterator for Iter {
    type Item = anyhow::Result<RuccoExpRef>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(car, cdr)| {
            let cdr_ptr = cdr.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?;
            let x = match &*cdr_ptr.borrow() {
                RuccoExp::Atom(RuccoAtom::Symbol(sym)) if sym == "nil" => Ok(car),
                RuccoExp::Atom(..) => anyhow::bail!(RuccoRuntimeErr::WrongTypeArgument {
                    name: "iter".to_string(),
                    expected: RuccoDataType::Cons,
                    actual: RuccoActualDataType::from(&*cdr_ptr.borrow())
                }),
                _ => Ok(car),
            };
            x
        })
    }
}

impl RuccoExp {
    pub fn cons_iter(&self) -> anyhow::Result<ConsIter> {
        match self {
            RuccoExp::Atom(_) => anyhow::bail!(RuccoRuntimeErr::WrongTypeArgument {
                name: "into_iter".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(self)
            }),
            RuccoExp::Cons { car, cdr } => Ok(ConsIter {
                car: Some(car.clone()),
                cdr: Some(cdr.clone()),
            }),
        }
    }

    pub fn iter(&self) -> anyhow::Result<Iter> {
        if matches!(self, RuccoExp::Atom(RuccoAtom::Symbol(s)) if s == "nil") {
            return Ok(Iter(ConsIter {
                car: None,
                cdr: None,
            }));
        }
        Ok(Iter(self.cons_iter()?))
    }

    pub fn cons_iter_ptr(
        &self,
    ) -> anyhow::Result<impl Iterator<Item = (RuccoExpRefStrong, RuccoExpRefStrong)>> {
        let cells = self
            .cons_iter()?
            .map(|(car, cdr)| {
                Ok((
                    car.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?,
                    cdr.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?,
                ))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(cells.into_iter())
    }

    pub fn iter_ptr(
        &self,
    ) -> anyhow::Result<impl Iterator<Item = anyhow::Result<RuccoExpRefStrong>>> {
        Ok(self.iter()?.map(|item| {
            item?
                .upgrade()
                .ok_or_else(|| RuccoRuntimeErr::InvalidReference.into())
        }))
    }
}

/// Setters
impl RuccoExp {
    /// Set car of the value
    ///
    /// # Examples
    /// ```
    /// use rucco::types::*;
    /// use std::rc::Rc;
    /// use std::cell::RefCell;
    ///
    /// let mut arena = RuccoArena::default();
    /// let nil = arena.alloc_symbol("nil");
    /// let c1 = arena.alloc(1.into());
    /// let c2 = arena.alloc(2.into());
    /// let c3 = arena.alloc(3.into());
    ///
    /// let e1 = arena.alloc((&c1, &nil).into());
    /// let e2 = arena.alloc((&c2, &e1).into());
    /// let e3 = arena.alloc((&c3, &e2).into());
    /// assert_eq!(e3.upgrade().unwrap().borrow().to_string(), "(3 2 1)");
    ///
    /// let v1 = arena.alloc(42.into());
    /// let e2_ptr = e2.upgrade().unwrap();
    /// e2_ptr.borrow_mut().setcar(&v1).unwrap();
    /// assert_eq!(e3.upgrade().unwrap().borrow().to_string(), "(3 42 1)");
    /// ```
    pub fn setcar<'a>(&mut self, car: &'a RuccoExpRef) -> anyhow::Result<&'a RuccoExpRef> {
        match self {
            RuccoExp::Cons {
                car: ref mut cons_car,
                ..
            } => *cons_car = car.clone(),
            RuccoExp::Atom(_) => anyhow::bail!(RuccoRuntimeErr::WrongTypeArgument {
                name: "setcar".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(&*self)
            }),
        }

        Ok(car)
    }

    /// Set cdr of the value
    ///
    /// # Examples
    /// ```
    /// use rucco::types::*;
    /// use std::rc::Rc;
    /// use std::cell::RefCell;
    ///
    /// let mut arena = RuccoArena::default();
    /// let nil = arena.alloc_symbol("nil");
    /// let c1 = arena.alloc(1.into());
    /// let c2 = arena.alloc(2.into());
    /// let c3 = arena.alloc(3.into());
    ///
    /// let e1 = arena.alloc((&c1, &nil).into());
    /// let e2 = arena.alloc((&c2, &e1).into());
    /// let e3 = arena.alloc((&c3, &e2).into());
    /// assert_eq!(e3.upgrade().unwrap().borrow().to_string(), "(3 2 1)");
    ///
    /// let v1 = arena.alloc(42.into());
    /// let e2_ptr = e2.upgrade().unwrap();
    /// e2_ptr.borrow_mut().setcdr(&v1).unwrap();
    /// assert_eq!(e3.upgrade().unwrap().borrow().to_string(), "(3 2 . 42)");
    /// ```
    pub fn setcdr<'a>(&mut self, cdr: &'a RuccoExpRef) -> anyhow::Result<&'a RuccoExpRef> {
        match self {
            RuccoExp::Cons {
                cdr: ref mut cons_cdr,
                ..
            } => *cons_cdr = cdr.clone(),
            RuccoExp::Atom(_) => anyhow::bail!(RuccoRuntimeErr::WrongTypeArgument {
                name: "setcdr".to_string(),
                expected: RuccoDataType::Cons,
                actual: RuccoActualDataType::from(&*self)
            }),
        }

        Ok(cdr)
    }
}

#[cfg(test)]
mod tests {
    use super::super::RuccoArena;
    use super::*;

    #[test]
    fn test_cons() {
        let mut arena = RuccoArena::default();
        let nil = arena.alloc_symbol("nil");
        let c1 = arena.alloc(1.into());
        let c2 = arena.alloc(2.into());
        let c3 = arena.alloc(3.into());

        let e1 = arena.alloc((&c1, &nil).into());
        let e2 = arena.alloc((&c2, &e1).into());
        let e3 = arena.alloc((&c3, &e2).into());
        assert_eq!(e3.upgrade().unwrap().borrow().to_string(), "(3 2 1)");
    }

    #[test]
    fn test_iter_ptr() {
        let mut arena = RuccoArena::default();
        let nil = arena.alloc_symbol("nil");
        let c1 = arena.alloc(1.into());
        let c2 = arena.alloc(2.into());
        let c3 = arena.alloc(3.into());

        let e1 = arena.alloc((&c1, &nil).into());
        let e2 = arena.alloc((&c2, &e1).into());
        let e3 = arena.alloc((&c3, &e2).into());

        let e3_ptr = e3.upgrade().unwrap();
        let e3_ptr_own = e3_ptr.borrow();
        let mut iter = e3_ptr_own.iter_ptr().unwrap();
        assert_eq!(*iter.next().unwrap().unwrap().borrow(), 3.into());
        assert_eq!(*iter.next().unwrap().unwrap().borrow(), 2.into());
        assert_eq!(*iter.next().unwrap().unwrap().borrow(), 1.into());
        assert!(iter.next().is_none());
    }

    #[test]
    fn iterators_report_dangling_references() {
        let mut arena = RuccoArena::default();
        let one = arena.alloc(1.into());
        let nil = arena.alloc_symbol("nil");
        for cons in [
            RuccoExp::from((Weak::new(), nil)),
            RuccoExp::from((one, Weak::new())),
        ] {
            let err = cons.iter_ptr().unwrap().next().unwrap().unwrap_err();
            assert!(matches!(
                err.downcast_ref(),
                Some(RuccoRuntimeErr::InvalidReference)
            ));
            assert!(cons.cons_iter_ptr().is_err());
            assert!(cons.to_string().contains("#<invalid-reference>"));
        }
    }

    #[test]
    fn test_cons_refcell() {
        let mut arena = RuccoArena::default();

        // cons
        let nil = arena.alloc_symbol("nil");
        let v1 = arena.alloc(5.into());
        let v2 = arena.alloc(6.into());
        let v3 = arena.alloc(10.into());

        let a = arena.alloc((&v1, &nil).into());
        let b = arena.alloc((&v2, &a).into());
        let c = arena.alloc((&v3, &a).into());

        assert_eq!(a.upgrade().unwrap().borrow().to_string(), "(5)");
        assert_eq!(b.upgrade().unwrap().borrow().to_string(), "(6 5)");
        assert_eq!(c.upgrade().unwrap().borrow().to_string(), "(10 5)");

        // modify atom
        let v1_ptr = v1.upgrade().unwrap();
        *v1_ptr.borrow_mut() = 15.into();

        assert_eq!(a.upgrade().unwrap().borrow().to_string(), "(15)");
        assert_eq!(b.upgrade().unwrap().borrow().to_string(), "(6 15)");
        assert_eq!(c.upgrade().unwrap().borrow().to_string(), "(10 15)");

        // modify cons
        let w1 = arena.alloc(42.into());
        let w2 = arena.alloc(43.into());

        let a_ptr = a.upgrade().unwrap();
        *a_ptr.borrow_mut() = (&w1, &w2).into();

        assert_eq!(a.upgrade().unwrap().borrow().to_string(), "(42 . 43)");
        assert_eq!(b.upgrade().unwrap().borrow().to_string(), "(6 42 . 43)");
        assert_eq!(c.upgrade().unwrap().borrow().to_string(), "(10 42 . 43)");

        // modify car
        let x1 = arena.alloc(100.into());

        let a_ptr = a.upgrade().unwrap();
        match *a_ptr.borrow_mut() {
            RuccoExp::Cons { ref mut car, .. } => *car = x1,
            _ => panic!("not cons"),
        }

        assert_eq!(a.upgrade().unwrap().borrow().to_string(), "(100 . 43)");
        assert_eq!(b.upgrade().unwrap().borrow().to_string(), "(6 100 . 43)");
        assert_eq!(c.upgrade().unwrap().borrow().to_string(), "(10 100 . 43)");
    }
}
