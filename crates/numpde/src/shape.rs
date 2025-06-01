pub mod d2 {
    use std::marker::PhantomData;

    use num_traits::Float;

    pub trait ShapeFunction<T: Float> {
        type OutputType;

        fn eval(x: T, y: T) -> Self::OutputType;
        fn eval_dx(x: T, y: T) -> Self::OutputType;
        fn eval_dy(x: T, y: T) -> Self::OutputType;
    }

    pub struct Shape1<T> {
        _marker: PhantomData<T>,
    }

    impl<T: Float> ShapeFunction<T> for Shape1<T> {
        type OutputType = (T, T, T);

        fn eval(x: T, y: T) -> Self::OutputType {
            (T::one() - x - y, x, y)
        }

        fn eval_dx(_x: T, _y: T) -> Self::OutputType {
            (-T::one(), T::one(), T::zero())
        }

        fn eval_dy(_x: T, _y: T) -> Self::OutputType {
            (-T::one(), T::zero(), T::one())
        }
    }
}
